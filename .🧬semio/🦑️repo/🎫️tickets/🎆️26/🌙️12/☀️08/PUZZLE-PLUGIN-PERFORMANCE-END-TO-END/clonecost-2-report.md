# clonecost-2 report

## Task 1 (linear quote, bounded stack): NOT achieved, no engine change kept
Measured with a temporary stack probe (removed), derive crate, `Recursive{text,next:Option<Box<Self>>}`, debug build:
- Native stack per nesting level: advance about 60 KB, close about 60 KB, close quote about 65 KB, advance quote about 26 KB (depth 8/16/32 gave 480/960/1920 KB for advance). Depth 255 therefore needs about 15 MB; the 2 MB test stack allows about 8 KB per level.
- One nesting level is 7 cursors (4 Field, Option, Box, Record), each a 2-4 frame call with large debug frames in `advance_reply`/`close_reply` and in the reply-scope plumbing. A frame diet or a per-node quote cache cannot close a 7x gap. Bounded stack needs the effect/reply-scope protocol itself to become iterative (an explicit continuation stack across Field/Option/Box/Record), a redesign of the contract, not an edit of the four cursors.
- Time: cloning the chain is O(depth^2) in total (26 ms, 119 ms, 490 ms at depth 8, 16, 32): O(depth) turns, each re-walking the chain. A per-node quote memo (`QuoteMemo`, cleared on every mutating entry and exit, covering Field/Option/Box/Record close demand, close work and terminal verdict) compiled and ran, but did not change that scaling, so I reverted it. The remaining O(depth) per turn is the recursive descent itself (native recursion, same stack cost).
- Consequence: the store test `recursive_depth_envelope_*` (depth 255) still cannot run on the default stack; as a bounded-time test it is also not finishing (about 15 min with the default stack before I stopped it; the previous lane saw the same on 256 MB). Not claimed fixed. A law that pins it cannot be added until the protocol is iterative (a depth-255 derive law would abort the test binary with a stack overflow).
- Tree state: all my engine/test edits are reverted. Net diff of this lane in the framework is empty.
- Evidence of one process error: a scripted edit hit the wrong `take` in record-cursor and broke retained-clone compilation from about 17:30 to 17:34:29; restored and reported to the coordinator. The probe2 build at 17:57 compiled.

## Task 2 gates (tree = previous lane's state), logs in `T/🗑️generated/clonecost2/`
| gate | result |
|---|---|
| derive crate (all tests, incl. `inline_clone_turns`, `cold-owner`, `neutral_owner`) | 97 passed, 0 failed |
| value-retirement (incl. controlled-retirement laws) | 37 passed, 0 failed |
| paged crate (`semio-framework-value-paged`, incl. neutral/native-owner fixtures) | 7 passed, 0 failed |
| 2D snapshot retained-clone crate (largeNodes cap 1,000,000) | 29/29 |
| 2D mutations lib (`mut-any`) | 40 passed |
| 2D unit lib | 119 passed, 1 failed: only `original_node_emission_publishes_and_undoes_with_exact_receipts` (known) |
| 5D unit-2 lib | 112/112 |
| 5D `apply_sharing` | see end of file |
| store `retained_clone_tests` (all but the depth-255 test) | 11 passed, 2 failed |

Store failures:
- `recursive_partial_copy_cancels_within_the_declared_depth_envelope`: assertion at line 671 "closing the partial nesting takes at least one turn per live nested owner" (close turns <= 31 at 31 boxes). It passed before the inline-clone/single-pass quote changes per the earlier lane's notes (not verified); likely the lower bound is now wrong or inline batching leaves fewer live nested owners. Not diagnosed further (each run costs about 30 min of queue).
- `production_snapshot_read_lease_survives_multiturn_copy_and_bounded_cancellation`: panics at line 442 `registry.terminal_is_empty()` in the first (String) half, after the String copy, its cursor close and `close_source`, while `owner` is still alive. The String cursor is unchanged by the previous lane (only an inline quote was added, which the single String does not use here), so this points at the snapshot-read registry, not the retained-clone engine. Undiagnosed.

## cold_ceiling on 2D owners
No 2D law in the crates run above breaches the per-turn bound (mutations lib, snapshot retained-clone, unit lib all pass), so no `#[retire_owned(cold_ceiling = 4096)]` was added by this lane. The candidate/inverse tests and source-custody `drain` live in the per-mutation `🎮️prepare` mirror packages (e.g. `🔌️handle/🪢️connect-handles/🎮️prepare/📦️packages`), which I did not run; they remain unverified.

## Files changed
None kept (all edits reverted). Scratch: `T/🗑️generated/clonecost2/` (logs, suite.sh, run.sh) to delete when the ticket closes.

## apply_sharing (5D)
`-p semio-s-artifact-puzzle-5d-v1 --lib apply_sharing`: 2 passed, 0 failed (non-zero).
