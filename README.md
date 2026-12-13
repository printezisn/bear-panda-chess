# Bear Panda Chess

A UCI chess engine written from scratch in Rust, built to search as deep as possible. It uses bitboards with magic bitboard sliding attacks, an alpha-beta search with a transposition table and the usual pruning and reduction techniques, and a PeSTO-style tapered evaluation.

The engine speaks the [UCI protocol](https://www.chessprogramming.org/UCI) on standard input and output, so it works with any UCI GUI (for example BanksiaGUI, Arena, or Cute Chess) and can be wrapped by bridges such as `lichess-bot`.

On my development machine (a Mac with an Apple M3 Pro) the main search thread runs at roughly 9 to 10 million nodes per second. The search is multithreaded ([Lazy SMP](#parallel-search-lazy-smp)): with four threads it reaches depth 18 from the starting position in roughly 30 to 50 seconds. The exact time varies from run to run, because the threads race each other.

Run as a Lichess bot (see [Playing online](#playing-online)), it settled at a rating between 2100 and 2200 in the pool of bots it was matched against. That is a rating against other bots, not a measured human rating.

## Contents

- [Building](#building)
- [Running](#running)
- [Supported UCI commands](#supported-uci-commands)
- [Architecture](#architecture)
- [Search techniques](#search-techniques)
- [Evaluation](#evaluation)
- [Playing online](#playing-online)
- [Testing](#testing)
- [Current limitations](#current-limitations)
- [Further reading](#further-reading)

## Building

You need a recent stable Rust toolchain (the crate uses edition 2024, so Rust 1.85 or newer). Install it with [rustup](https://rustup.rs).

```sh
git clone <this repository>
cd <repository directory>
cargo build --release
```

The binary is written to `target/release/chess` (`target\release\chess.exe` on Windows). Always use a release build: a debug build is many times slower.

Optional: to let the compiler use every instruction your CPU supports, build with

```sh
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

A binary built this way only runs on machines with the same CPU features, so do not distribute it.

## Running

The engine reads commands from standard input, one per line, and writes replies to standard output. Run it directly and type commands:

```sh
./target/release/chess
uci
isready
position startpos moves e2e4 e7e5
go movetime 5000
```

To use it in a GUI, add `target/release/chess` as a new UCI engine. The engine name is `Bear Panda Chess`.

Invalid commands are reported on standard error and do not stop the engine.

## Supported UCI commands

### Standard commands

| Command                           | Behaviour                                                                                                                                             |
| --------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `uci`                             | Prints `id name`, `id author`, the supported options (see below) and `uciok`.                                                                         |
| `isready`                         | Prints `readyok`. It is answered immediately, even while a search is running.                                                                         |
| `ucinewgame`                      | Resets the position to the starting position and clears the search state, including the transposition table (which keeps the configured `Hash` size). |
| `setoption name <id> [value <x>]` | Sets an option (see below). Unknown options are ignored.                                                                                              |
| `position startpos [moves ...]`   | Sets the starting position and plays the listed moves.                                                                                                |
| `position fen <fen> [moves ...]`  | Sets a position from a FEN string (all six fields are required) and plays the listed moves.                                                           |
| `go ...`                          | Starts a search and prints `bestmove` when it ends (see below).                                                                                       |
| `stop`                            | Stops the current search. The best move found so far is returned.                                                                                     |
| `quit`                            | Exits the engine. It also stops a running search first.                                                                                               |

### Options

| Option          | Type   | Default | Range   | Meaning                                                                                                                                                                                             |
| --------------- | ------ | ------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Hash`          | spin   | 16      | 1-1024  | Transposition table size in MiB. The table always has a power-of-two number of buckets, so the size is rounded down (for example 100 MiB becomes 64 MiB). Changing it allocates a new, empty table. |
| `Threads`       | spin   | 4       | 1-16    | Number of search threads (the main thread plus helpers).                                                                                                                                            |
| `Clear Hash`    | button |         |         | Empties the transposition table.                                                                                                                                                                    |
| `Move Overhead` | spin   | 100     | 0-10000 | Milliseconds subtracted from the time budget of every move, to allow for GUI and network lag. The remaining budget never goes below 10 ms. It does not apply to `infinite` or `depth` searches.     |

A value outside the range falls back to the default. Option names are case-sensitive.

Moves use long algebraic (coordinate) notation, for example `e2e4` or `e7e8q` for a promotion. A move that is not legal in the current position is rejected.

### `go` parameters

| Parameter                  | Meaning                                                                   |
| -------------------------- | ------------------------------------------------------------------------- |
| `wtime <ms>`, `btime <ms>` | Remaining time for White and Black.                                       |
| `winc <ms>`, `binc <ms>`   | Increment per move for White and Black.                                   |
| `movestogo <n>`            | Moves until the next time control.                                        |
| `movetime <ms>`            | Search for exactly this many milliseconds.                                |
| `depth <n>`                | Search to this depth.                                                     |
| `infinite`                 | Search until `stop` is received (or the maximum depth of 128 is reached). |

Parameters not given fall back to defaults. With no limit at all, the engine assumes a 30 minute game. When `depth` is given (and no `movetime`), the search runs to that depth with no time limit. When it has a clock, it spends `(remaining time + increment) / remaining moves` on the move, where the remaining move count is `movestogo` if given, or otherwise estimated from a 45-move game model based on the move number (after move 45 it assumes 20 more moves). During the first 10 moves of the game it spends only half of that budget, because opening moves matter less and the time is better spent in the middlegame. The `Move Overhead` option is then subtracted from the result.

While searching, the engine prints one `info` line per completed iteration of iterative deepening:

```
info depth 12 score cp 20 nodes 9700000 time ... nps ... pv e2e4 e7e5 ...
```

Mate scores are printed as `score mate <n>`.

### Debugging commands (not part of UCI)

| Command         | Behaviour                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `d`             | Prints the board and the current FEN.                                                                                                                        |
| `perft <depth>` | Runs [perft](https://www.chessprogramming.org/Perft) on six standard test positions up to the given depth and prints node counts, time and nodes per second. |

## Architecture

The code is split into a board layer, a search layer and a protocol layer.

```
src/
  main.rs                       input thread, stop flag, UCI loop
  uci.rs                        UCI command parsing and dispatch
  chessboard/
    bitboard.rs                 64-bit board sets and bit operations
    fen.rs                      FEN parsing and printing
    notation.rs                 coordinate notation <-> squares
    piece.rs, piece_move.rs     piece types, compact move type
    leaper_attacks.rs           knight, king and pawn attack tables
    sliding_attacks/            rook, bishop and queen magic bitboards
    state.rs                    position, move generation, make/unmake, legality
    zobrist.rs                  Zobrist hashing
    evaluation/
      pesto.rs                  PeSTO evaluation tables
      pawn.rs                   pawn structure evaluation (doubled, isolated)
  engine/
    search.rs                   iterative deepening, alpha-beta, quiescence, pruning
    transposition_table.rs      transposition table
    performance.rs              perft
```

### Threads and stopping

`main` starts a thread that reads standard input. It forwards commands to the main thread over a channel, and the main thread runs them one at a time. A few commands are handled directly by the input thread so they work during a search: `stop` sets a shared atomic flag, `isready` is answered immediately, and `quit` sets the flag and is then processed in order. The flag is only honoured while a `go` is pending or running, and it is cleared when a new `go` is received. The search checks the flag and its time limit regularly, so it can be interrupted while it is running.

For each `go`, the engine starts helper threads that search the same position (see [Parallel search](#parallel-search-lazy-smp)). The thread that runs the command is the main search thread: it prints the `info` lines and returns the move. When it finishes, it sets the stop flag so the helpers quit, waits for all of them to finish, and only then prints `bestmove`. The number of threads comes from the `Threads` option.

### Board representation

The position is stored as [bitboards](https://www.chessprogramming.org/Bitboards): one 64-bit integer per piece type and colour, with squares numbered A1 = 0 to H8 = 63. Attacks for knights, kings and pawns come from precomputed lookup tables. Rook, bishop and queen attacks use [magic bitboards](https://www.chessprogramming.org/Magic_Bitboards): the board occupancy is masked, multiplied by a per-square magic number and shifted to give an index into a shared attack table. The magic numbers are stored as constants. The code that found them is kept in the source but not used at run time.

### Move generation

Moves are generated [pseudo-legally](https://www.chessprogramming.org/Move_Generation) into a fixed-size array of 256 compact moves, so no heap allocation happens during search. Legality is checked after a move is made: if the mover's king is attacked, the move is undone and skipped. Generation can be limited to captures, which quiescence search uses. [Making and unmaking](https://www.chessprogramming.org/Make_Move) moves updates the bitboards, castling rights, en passant square, half-move clock, Zobrist hash and evaluation incrementally, and an undo record restores all of it. Correctness is checked with [perft](https://www.chessprogramming.org/Perft).

### Zobrist hashing and draws

Every position has a 64-bit [Zobrist hash](https://www.chessprogramming.org/Zobrist_Hashing) that is updated incrementally for pieces, side to move, castling rights and en passant. The hash identifies positions in the transposition table and detects [repetitions](https://www.chessprogramming.org/Repetitions) through the game history. The [fifty-move rule](https://www.chessprogramming.org/Fifty-move_Rule) is also applied, with checkmate taking precedence over it.

### Transposition table

The [transposition table](https://www.chessprogramming.org/Transposition_Table) has a fixed size, set by the `Hash` option (16 MiB by default, which is 2^18 buckets). Each bucket holds four 16-byte entries and is aligned to a 64-byte cache line, and the number of buckets is a power of two. An entry stores the position's hash (verified on every probe), the best move, the score, the depth and an age. The score type says whether it is exact, a lower bound or an upper bound. Replacement is by depth and age: within a bucket, the entry with the lowest `depth - 4 * age difference` is replaced, so old shallow entries go first. Mate scores are adjusted by ply when stored and loaded, so they stay correct when the same position is reached at a different distance from the root.

The table is shared by all search threads and is lock-free (see [Shared Hash Table](https://www.chessprogramming.org/Shared_Hash_Table), which describes the technique). Each entry is stored as two 64-bit atomic integers: one holds the packed move, score, node type, depth and age, and the other holds the hash XORed with the first. A reader recomputes the hash by XORing the two words and compares it with the position's hash. If another thread was writing the entry at the same moment, the two words come from different writes, the recomputed hash is wrong, and the entry is treated as a miss. No locks or waiting are needed. The worst case is that an occasional entry is lost. All table methods take `&self`, and the age counter is an atomic that only the main thread increments, once per `go`.

## Search techniques

The search is [negamax](https://www.chessprogramming.org/Negamax) with [alpha-beta pruning](https://www.chessprogramming.org/Alpha-Beta), driven by [iterative deepening](https://www.chessprogramming.org/Iterative_Deepening): depth 1, then 2, and so on, until time or the depth limit runs out. Each iteration's result seeds the move ordering of the next, and the principal variation is kept in a PV table.

### Move ordering

Good ordering is what makes alpha-beta fast. Moves are scored and picked lazily (the best remaining move is selected only when needed, so a cutoff means the rest are never sorted). From first to last:

1. The [principal variation](https://www.chessprogramming.org/Principal_Variation) move from the previous iteration.
2. The [hash move](https://www.chessprogramming.org/Hash_Move) from the transposition table.
3. Promotions with captures, then captures, ordered by [MVV-LVA](https://www.chessprogramming.org/MVV-LVA) (most valuable victim, least valuable attacker), including en passant.
4. Quiet promotions.
5. [Killer moves](https://www.chessprogramming.org/Killer_Heuristic): two quiet moves per ply that recently caused a beta cutoff.
6. Remaining quiet moves, ordered by the [history heuristic](https://www.chessprogramming.org/History_Heuristic): a table indexed by side, origin and destination square, increased by the remaining depth on every quiet cutoff and halved at the start of each search.

### Pruning and reductions

| Technique                                                                                 | Where                                  | Details                                                                                                                                                                                                                                                |
| ----------------------------------------------------------------------------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [Quiescence search](https://www.chessprogramming.org/Quiescence_Search)                   | Leaves                                 | Searches captures until the position is quiet, with a stand-pat score so the side to move is not forced to capture.                                                                                                                                    |
| [Delta pruning](https://www.chessprogramming.org/Delta_Pruning)                           | Quiescence                             | Skips a capture if stand-pat plus the captured piece's value plus a 200 centipawn margin still cannot reach alpha.                                                                                                                                     |
| [Reverse futility pruning](https://www.chessprogramming.org/Reverse_Futility_Pruning)     | Nodes with 6 or fewer plies remaining  | If the static evaluation minus 100 centipawns per remaining ply still beats beta, the node is cut off. Not used when in check, near the fifty-move limit, or with mate scores in the window.                                                           |
| [Null move pruning](https://www.chessprogramming.org/Null_Move_Pruning)                   | Nodes with more than 4 plies remaining | Gives the opponent a free move and searches 3 plies shallower with a null window. If that still beats beta, the node is cut off. Disabled when in check, in positions with only kings and pawns (zugzwang risk), and directly after another null move. |
| [Principal variation search](https://www.chessprogramming.org/Principal_Variation_Search) | Interior nodes                         | The first move gets a full window, later moves a null window, and a move that unexpectedly beats alpha is searched again with the full window.                                                                                                         |
| [Late move reductions](https://www.chessprogramming.org/Late_Move_Reductions)             | Interior nodes                         | Late moves in the ordering (index 4 and above), with at least 3 plies remaining: quiet non-killer moves that do not give check (in nodes that are not in check) are searched one ply shallower first, and re-searched at full depth if they look good. |

Together these reduce the effective branching factor from about 5 (plain alpha-beta with a transposition table) to roughly 2.1 to 2.7.

### Time management

The engine allocates a time budget per move as described in [`go` parameters](#go-parameters) and uses it as a hard limit. The search stops as soon as the budget is spent and returns the best move from the last completed iteration.

There is also a soft limit: after each completed iteration, the engine compares the time left in the budget with the time that iteration took. If the next iteration could not finish even if it took no longer than the last one, the search stops there instead of starting an iteration that would be aborted. This saves the time that an aborted iteration would waste. The result of the completed iteration is always kept.

### Parallel search (Lazy SMP)

The engine uses [Lazy SMP](https://www.chessprogramming.org/Lazy_SMP), the simplest way to search in parallel. Every thread runs the same iterative-deepening search from the same root position, with its own copy of the state, killer moves, history table and principal variation. The only things they share are the transposition table and the stop flag. There is no work splitting: a thread that has already searched a subtree leaves its result in the table, and the other threads find it when they reach the same position, which gives them more cutoffs and better hash moves.

Only the main thread prints `info` lines and chooses the move, so the `nodes` and `nps` values in `info` count the main thread only. The helper threads exist to fill the table. In my tests the main thread reaches a given depth several times faster with helpers than alone, although time-to-depth overstates the gain in playing strength.

## Evaluation

The static evaluation is the [PeSTO](https://www.chessprogramming.org/PeSTO's_Evaluation_Function) function: material plus [piece-square tables](https://www.chessprogramming.org/Piece-Square_Tables), with separate middlegame and endgame values for every piece and square. The two scores are blended with a [tapered evaluation](https://www.chessprogramming.org/Tapered_Eval) based on the amount of material left on the board (the game phase). The score is updated incrementally in make/unmake instead of being recomputed from scratch at every node. Values are in centipawns (a pawn is roughly 100).

On top of PeSTO, a pawn structure term is added for each side, and the evaluation uses White's value minus Black's. It loops over the pawns of one colour and applies:

| Term          | Value                                                                       |
| ------------- | --------------------------------------------------------------------------- |
| Doubled pawns | -20 centipawns for each extra pawn on a file, counted once per file.        |
| Isolated pawn | -10 centipawns for each pawn that has no friendly pawn on an adjacent file. |

The masks used to test these conditions are computed at compile time. The pawn term is not incremental, so it is recomputed on every evaluation. When it was first added, together with a passed pawn bonus, it cost roughly 10% of the search speed; the cost has not been measured again since. The weights are hand-picked and untuned, and they are the same in the middlegame and in the endgame.

Two other terms were tried and removed because the engine seemed to play worse with them in games against other bots: a king safety term (a pawn shield in front of a castled king, plus penalties for open files next to the king, fading out with the game phase), and a passed pawn bonus (10 centipawns per rank advanced). The PeSTO pawn tables already reward advanced pawns, which may be why the second one did not help.

## Playing online

The engine can play on Lichess as a bot through [lichess-bot](https://github.com/lichess-bot-devs/lichess-bot), which connects to a Lichess BOT account and talks to the engine over UCI. In lichess-bot's `config.yml`, set the engine's `dir` and `name` to the release binary and `protocol` to `uci`, and pass options under `uci_options` (the engine supports `Hash`, `Threads` and `Move Overhead`). Raise `Move Overhead` if the bot loses time to network lag. Keep `config.yml` and the API token out of version control.

## Testing

```sh
cargo test --release
```

The unit tests cover bitboards, FEN parsing, notation, attack tables, magic bitboards, move generation details, the transposition table and more. For move generator correctness, run `perft` from the UCI prompt and compare the node counts with the published values on the [Chess Programming Wiki](https://www.chessprogramming.org/Perft_Results) (the six positions the engine runs are the standard ones from that page).

## Current limitations

- **Helpers are identical.** Helper threads run the same search as the main thread, with no variation in start depth or move ordering, so they duplicate some work. They also use Rust's default thread stack size.
- **Options.** Only `Hash`, `Threads`, `Clear Hash` and `Move Overhead` exist. Out-of-range values fall back to the default instead of being clamped, option names are case-sensitive, and changing `Hash` or clearing it allocates a new table, which is slow for large sizes.
- **`go` parameters.** `searchmoves`, `nodes`, `mate` and `ponder` are not supported.
- **Time management is basic.** The only safety margin for GUI/network lag is the fixed `Move Overhead` option, and there is no early stop for forced mates or positions with a single legal move, and the soft limit is a simple estimate (the next iteration is assumed to take no longer than the last one), so some iterations are still started and aborted. Each helper thread also applies the soft limit on its own timing.
- **Evaluation.** Material, piece-square tables and a simple pawn structure term (doubled and isolated pawns, untuned, and the same in the middlegame and endgame). There is no king safety or passed pawn evaluation (both were tried and removed), mobility, piece bonuses or NNUE.
- **Search.** There is no static exchange evaluation (SEE), futility pruning, or aspiration windows.

## Further reading

Most of the techniques above are described on the [Chess Programming Wiki](https://www.chessprogramming.org):

- [Bitboards](https://www.chessprogramming.org/Bitboards), [Magic Bitboards](https://www.chessprogramming.org/Magic_Bitboards), [Perft](https://www.chessprogramming.org/Perft), [Forsyth-Edwards Notation](https://www.chessprogramming.org/Forsyth-Edwards_Notation)
- [Zobrist Hashing](https://www.chessprogramming.org/Zobrist_Hashing), [Transposition Table](https://www.chessprogramming.org/Transposition_Table), [Shared Hash Table](https://www.chessprogramming.org/Shared_Hash_Table), [Lazy SMP](https://www.chessprogramming.org/Lazy_SMP)
- [Negamax](https://www.chessprogramming.org/Negamax), [Alpha-Beta](https://www.chessprogramming.org/Alpha-Beta), [Iterative Deepening](https://www.chessprogramming.org/Iterative_Deepening), [Quiescence Search](https://www.chessprogramming.org/Quiescence_Search)
- [Move Ordering](https://www.chessprogramming.org/Move_Ordering), [Killer Heuristic](https://www.chessprogramming.org/Killer_Heuristic), [History Heuristic](https://www.chessprogramming.org/History_Heuristic)
- [Null Move Pruning](https://www.chessprogramming.org/Null_Move_Pruning), [Reverse Futility Pruning](https://www.chessprogramming.org/Reverse_Futility_Pruning), [Delta Pruning](https://www.chessprogramming.org/Delta_Pruning), [Late Move Reductions](https://www.chessprogramming.org/Late_Move_Reductions), [Principal Variation Search](https://www.chessprogramming.org/Principal_Variation_Search)
- [PeSTO's Evaluation Function](https://www.chessprogramming.org/PeSTO's_Evaluation_Function), [Tapered Eval](https://www.chessprogramming.org/Tapered_Eval)
- [UCI](https://www.chessprogramming.org/UCI)
