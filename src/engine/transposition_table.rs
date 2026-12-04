use std::sync::atomic::AtomicU8;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use super::super::chessboard::piece_move::Move;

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
    /// Calculates a score for the node
    pub fn score(&self, current_age: u8) -> i16 {
        i16::from(self.depth) - i16::from(current_age.wrapping_sub(self.age)) * AGE_WEIGHT
    }
}

/// Represents the storage of a node  in atomic format
#[derive(Debug)]
struct TranspositionTableNodeStorage {
    hash: AtomicU64,
    content: AtomicU64,
}

impl TranspositionTableNodeStorage {
    pub fn new(node: TranspositionTableNode) -> Self {
        let instance = Self {
            hash: AtomicU64::new(0),
            content: AtomicU64::new(0),
        };

        instance.set_node(node);
        instance
    }

    /// Sets the internal atomic integers based on the provided node
    pub fn set_node(&self, node: TranspositionTableNode) {
        #[allow(clippy::cast_sign_loss)]
        let content = u64::from(node.best_move.value())
            | (u64::from(node.score as u16) << 16)
            | ((node.node_type as u64) << 32)
            | (u64::from(node.depth) << 40)
            | (u64::from(node.age) << 48);
        let hash = content ^ node.state_zobrist_hash;

        self.hash.store(hash, Ordering::Relaxed);
        self.content.store(content, Ordering::Relaxed);
    }

    /// Loads the node
    pub fn load(&self) -> TranspositionTableNode {
        let content = self.content.load(Ordering::Relaxed);
        let hash = self.hash.load(Ordering::Relaxed);

        TranspositionTableNode {
            state_zobrist_hash: hash ^ content,
            best_move: Move::from_value(content as u16),
            score: (content >> 16) as i16,
            node_type: unsafe {
                std::mem::transmute::<u8, TranspositionTableNodeType>((content >> 32) as u8)
            },
            depth: (content >> 40) as u8,
            age: (content >> 48) as u8,
        }
    }
}

/// Represents the buckets each cell of the transposition table has
#[derive(Debug)]
#[repr(align(64))]
pub struct TranspositionTableBuckets {
    nodes: [TranspositionTableNodeStorage; 4],
}

impl TranspositionTableBuckets {
    /// Creates a new empty instance
    pub fn new() -> Self {
        Self {
            nodes: std::array::from_fn(|_| {
                TranspositionTableNodeStorage::new(TranspositionTableNode {
                    state_zobrist_hash: 0,
                    best_move: Move::empty(),
                    score: 0,
                    node_type: TranspositionTableNodeType::Exact,
                    depth: 0,
                    age: 0,
                })
            }),
        }
    }

    /// Finds and returns a node based on a zobrist hash. It returns None if not found.
    pub fn find(&self, state_zobrist_hash: u64) -> Option<TranspositionTableNode> {
        for storage in &self.nodes {
            let node = storage.load();
            if node.state_zobrist_hash == state_zobrist_hash {
                return Some(node);
            }
        }

        None
    }

    /// Inserts a new node into the buckets
    pub fn insert(&self, node: TranspositionTableNode) {
        let mut same_position_slot: usize = usize::MAX;
        let mut first_empty_slot: usize = usize::MAX;
        let mut min_score_slot: usize = usize::MAX;
        let mut min_score: i16 = i16::MAX;

        for (i, storage) in &mut self.nodes.iter().enumerate() {
            let existing_node = storage.load();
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
            self.nodes[slot].load().best_move
        } else {
            node.best_move
        };

        self.nodes[slot].set_node(TranspositionTableNode {
            state_zobrist_hash: node.state_zobrist_hash,
            best_move,
            score: node.score,
            node_type: node.node_type,
            depth: node.depth,
            age: node.age,
        });
    }
}

/// A transposition table containing already passed positions and their best moves
#[derive(Debug)]
pub struct TranspositionTable {
    table: Vec<TranspositionTableBuckets>,
    current_age: AtomicU8,
    table_size: usize,
}

impl TranspositionTable {
    /// Creates a new instance
    pub fn new(table_size_in_mb: usize) -> Self {
        let table_size = if (1..=1024).contains(&table_size_in_mb) {
            1 << (table_size_in_mb * 1024 * 1024 / size_of::<TranspositionTableBuckets>()).ilog2()
        } else {
            1 << (16 * 1024 * 1024 / size_of::<TranspositionTableBuckets>()).ilog2()
        };

        let mut table = Vec::with_capacity(table_size);
        for _ in 0..table_size {
            table.push(TranspositionTableBuckets::new());
        }

        Self {
            table,
            current_age: AtomicU8::new(0),
            table_size,
        }
    }

    /// Returns the current age
    pub fn current_age(&self) -> u8 {
        self.current_age.load(Ordering::Relaxed)
    }

    /// Bumps the current age (adding 1)
    pub fn bump_current_age(&self) {
        self.current_age.fetch_add(1, Ordering::Relaxed);
    }

    /// Tries to find an return an existing position with the specified hash
    pub fn find(&self, state_zobrist_hash: u64) -> Option<TranspositionTableNode> {
        let index = state_zobrist_hash as usize & (self.table_size - 1);
        self.table[index].find(state_zobrist_hash)
    }

    /// Inserts a new position into the transposition table
    pub fn insert(&self, node: TranspositionTableNode) {
        let index = node.state_zobrist_hash as usize & (self.table_size - 1);
        self.table[index].insert(node);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::chessboard::piece_move::MoveType;

    use super::*;

    #[test]
    fn test_buckets_insert_with_empty_slot() {
        let buckets = TranspositionTableBuckets::new();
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

        assert_eq!(buckets.nodes[0].load().state_zobrist_hash, 1);
        assert_eq!(buckets.nodes[1].load().state_zobrist_hash, 2);
        assert_eq!(buckets.nodes[2].load().state_zobrist_hash, 0);
        assert_eq!(buckets.nodes[3].load().state_zobrist_hash, 0);
    }

    #[test]
    fn test_buckets_insert_with_existing_hash() {
        let buckets = TranspositionTableBuckets::new();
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

        assert_eq!(buckets.nodes[0].load().state_zobrist_hash, 1);
        assert_eq!(buckets.nodes[0].load().depth, 2);
        assert_eq!(buckets.nodes[1].load().state_zobrist_hash, 0);
        assert_eq!(buckets.nodes[2].load().state_zobrist_hash, 0);
        assert_eq!(buckets.nodes[3].load().state_zobrist_hash, 0);
    }

    #[test]
    fn test_buckets_insert_with_full_buckets() {
        let buckets = TranspositionTableBuckets::new();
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

        assert_eq!(buckets.nodes[0].load().state_zobrist_hash, 1);
        assert_eq!(buckets.nodes[1].load().state_zobrist_hash, 2);
        assert_eq!(buckets.nodes[2].load().state_zobrist_hash, 5);
        assert_eq!(buckets.nodes[3].load().state_zobrist_hash, 4);
    }

    #[test]
    fn test_buckets_insert_with_non_empty_best_move() {
        let buckets = TranspositionTableBuckets::new();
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
            buckets.nodes[2].load().best_move,
            Move::new(1, 4, MoveType::Capture)
        );
    }

    #[test]
    fn test_buckets_insert_with_empty_best_move() {
        let buckets = TranspositionTableBuckets::new();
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
            buckets.nodes[2].load().best_move,
            Move::new(0, 4, MoveType::Capture)
        );
    }

    #[test]
    fn test_buckets_find_with_existing_hash() {
        let buckets = TranspositionTableBuckets::new();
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
        assert_eq!(node, Some(buckets.nodes[2].load()));
    }

    #[test]
    fn test_buckets_find_with_non_existing_hash() {
        let buckets = TranspositionTableBuckets::new();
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
        let transposition_table = TranspositionTable::new(16);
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

        assert_eq!(result, Some(node));
    }
}
