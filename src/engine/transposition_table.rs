use super::super::chessboard::piece_move::Move;

const MAX_BITS: u64 = 18;
const TABLE_SIZE: usize = 2_usize.pow(MAX_BITS as u32);
const AGE_WEIGHT: i16 = 4;

/// Indicates the kind of score found for the node's state
#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum TranspositionTableNodeType {
    Exact,
    UpperBound,
    LowerBound,
}

/// A node in the transposition table
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct TranspositionTableNode {
    pub state_zobrist_hash: u64,
    pub best_move: Move,
    pub score: i16,
    pub node_type: TranspositionTableNodeType,
    pub depth: u8,
    pub age: u8,
}

impl TranspositionTableNode {
    /// Creates a new empty instance
    pub fn new() -> Self {
        Self {
            state_zobrist_hash: 0,
            best_move: Move::empty(),
            score: 0,
            node_type: TranspositionTableNodeType::Exact,
            depth: 0,
            age: 0,
        }
    }

    /// Calculates a score for the node
    pub fn score(&self, current_age: u8) -> i16 {
        i16::from(self.depth) - i16::from(current_age.wrapping_sub(self.age)) * AGE_WEIGHT
    }
}

/// Represents the buckets each cell of the transposition table has
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(align(64))]
pub struct TranspositionTableBuckets {
    nodes: [TranspositionTableNode; 4],
}

impl TranspositionTableBuckets {
    /// Creates a new empty instance
    pub fn new() -> Self {
        Self {
            nodes: [TranspositionTableNode::new(); 4],
        }
    }

    /// Finds and returns a node based on a zobrist hash. It returns None if not found.
    pub fn find(&self, state_zobrist_hash: u64) -> Option<&TranspositionTableNode> {
        self.nodes
            .iter()
            .find(|n| n.state_zobrist_hash == state_zobrist_hash)
    }

    /// Inserts a new node into the buckets
    pub fn insert(&mut self, node: TranspositionTableNode) {
        let mut same_position_slot: usize = usize::MAX;
        let mut first_empty_slot: usize = usize::MAX;
        let mut min_score_slot: usize = usize::MAX;
        let mut min_score: i16 = i16::MAX;

        for (i, existing_node) in &mut self.nodes.iter().enumerate() {
            if existing_node.state_zobrist_hash == node.state_zobrist_hash {
                same_position_slot = i;
                break;
            }
            if existing_node.state_zobrist_hash == 0 && first_empty_slot == usize::MAX {
                first_empty_slot = i;
            }
            if existing_node.score(node.age) < min_score {
                min_score_slot = i;
                min_score = existing_node.score(node.age);
            }
        }

        let slot = if same_position_slot != usize::MAX {
            same_position_slot
        } else if first_empty_slot != usize::MAX {
            first_empty_slot
        } else {
            min_score_slot
        };

        let best_move = if node.best_move == Move::empty() && same_position_slot != usize::MAX {
            self.nodes[slot].best_move
        } else {
            node.best_move
        };

        self.nodes[slot] = node;
        self.nodes[slot].best_move = best_move;
    }
}

/// A transposition table containing already passed positions and their best moves
#[derive(Clone, Debug)]
pub struct TranspositionTable {
    table: Vec<TranspositionTableBuckets>,
    current_age: u8,
}

impl TranspositionTable {
    /// Creates a new instance
    pub fn new() -> Self {
        let mut table = Vec::with_capacity(TABLE_SIZE);
        for _ in 0..TABLE_SIZE {
            table.push(TranspositionTableBuckets::new());
        }

        Self {
            table,
            current_age: 0,
        }
    }

    /// Returns the current age
    pub fn current_age(&self) -> u8 {
        self.current_age
    }

    /// Bumps the current age (adding 1)
    pub fn bump_current_age(&mut self) {
        self.current_age = self.current_age.wrapping_add(1);
    }

    /// Tries to find an return an existing position with the specified hash
    pub fn find(&self, state_zobrist_hash: u64) -> Option<&TranspositionTableNode> {
        let index = state_zobrist_hash as usize & (TABLE_SIZE - 1);
        self.table[index].find(state_zobrist_hash)
    }

    /// Inserts a new position into the transposition table
    pub fn insert(&mut self, node: TranspositionTableNode) {
        let index = node.state_zobrist_hash as usize & (TABLE_SIZE - 1);
        self.table[index].insert(node);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::chessboard::piece_move::MoveType;

    use super::*;

    #[test]
    fn test_buckets_insert_with_empty_slot() {
        let mut buckets = TranspositionTableBuckets::new();
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 1,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 2,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 2,
            score: 0,
            best_move: Move::empty(),
        });

        assert_eq!(buckets.nodes[0].state_zobrist_hash, 1);
        assert_eq!(buckets.nodes[1].state_zobrist_hash, 2);
        assert_eq!(buckets.nodes[2].state_zobrist_hash, 0);
        assert_eq!(buckets.nodes[3].state_zobrist_hash, 0);
    }

    #[test]
    fn test_buckets_insert_with_existing_hash() {
        let mut buckets = TranspositionTableBuckets::new();
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 1,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 2,
            score: 0,
            best_move: Move::empty(),
        });

        assert_eq!(buckets.nodes[0].state_zobrist_hash, 1);
        assert_eq!(buckets.nodes[0].depth, 2);
        assert_eq!(buckets.nodes[1].state_zobrist_hash, 0);
        assert_eq!(buckets.nodes[2].state_zobrist_hash, 0);
        assert_eq!(buckets.nodes[3].state_zobrist_hash, 0);
    }

    #[test]
    fn test_buckets_insert_with_full_buckets() {
        let mut buckets = TranspositionTableBuckets::new();
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 4,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 2,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 2,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 3,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 1,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 4,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 3,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 5,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 5,
            score: 0,
            best_move: Move::empty(),
        });

        assert_eq!(buckets.nodes[0].state_zobrist_hash, 1);
        assert_eq!(buckets.nodes[1].state_zobrist_hash, 2);
        assert_eq!(buckets.nodes[2].state_zobrist_hash, 5);
        assert_eq!(buckets.nodes[3].state_zobrist_hash, 4);
    }

    #[test]
    fn test_buckets_insert_with_non_empty_best_move() {
        let mut buckets = TranspositionTableBuckets::new();
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 4,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 2,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 2,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 3,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 1,
            score: 0,
            best_move: Move::new(0, 4, MoveType::Capture),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 4,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 3,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 3,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 5,
            score: 0,
            best_move: Move::new(1, 4, MoveType::Capture),
        });

        assert_eq!(
            buckets.nodes[2].best_move,
            Move::new(1, 4, MoveType::Capture)
        );
    }

    #[test]
    fn test_buckets_insert_with_empty_best_move() {
        let mut buckets = TranspositionTableBuckets::new();
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 4,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 2,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 2,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 3,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 1,
            score: 0,
            best_move: Move::new(0, 4, MoveType::Capture),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 4,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 3,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 3,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 5,
            score: 0,
            best_move: Move::empty(),
        });

        assert_eq!(
            buckets.nodes[2].best_move,
            Move::new(0, 4, MoveType::Capture)
        );
    }

    #[test]
    fn test_buckets_find_with_existing_hash() {
        let mut buckets = TranspositionTableBuckets::new();
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 4,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 2,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 2,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 3,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 1,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 4,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 3,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 5,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 5,
            score: 0,
            best_move: Move::empty(),
        });

        let node = buckets.find(5);
        assert_eq!(node, Some(&buckets.nodes[2]));
    }

    #[test]
    fn test_buckets_find_with_non_existing_hash() {
        let mut buckets = TranspositionTableBuckets::new();
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 1,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 4,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 2,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 2,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 3,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 1,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 4,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 3,
            score: 0,
            best_move: Move::empty(),
        });
        buckets.insert(TranspositionTableNode {
            state_zobrist_hash: 5,
            node_type: TranspositionTableNodeType::Exact,
            age: 0,
            depth: 5,
            score: 0,
            best_move: Move::empty(),
        });

        let node = buckets.find(6);
        assert_eq!(node, None);
    }

    #[test]
    fn test_transposition_table() {
        let mut transposition_table = TranspositionTable::new();
        let node = TranspositionTableNode {
            state_zobrist_hash: 1,
            age: transposition_table.current_age(),
            best_move: Move::empty(),
            depth: 1,
            node_type: TranspositionTableNodeType::Exact,
            score: 1,
        };

        transposition_table.insert(node);

        let result = transposition_table.find(1);

        assert_eq!(result, Some(&node));
    }
}
