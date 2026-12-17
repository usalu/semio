# Retained clone: per-turn cost constant in nesting depth (Dec 15)

## Current protocol (before)
- A clone is a tree of typed cursors: `Record` rows and `Option`/`Box` children each sit behind a `RetainedFieldCursor` (the field owns the admitted source projection and the child cursor). A turn enters the root through `advance_into` and each level re-enters the next one: record, row field, option, field, box, field, record, about six frames per recursive record.
- Per level and turn: quote (single pass since Dec 14), grant admission, `route` key and reply scope (`progress()`), captured-source authentication, effect reborrow. Close does the same down the chain and additionally re-quotes `close_demands` at every level (quadratic per close turn).
- Only the deepest frame does real work; every ancestor just forwards. That forwarding is the whole depth-proportional cost, also in stack depth.

## Design (after): an intrusive frame stack
- Frames are field cursors (`RetainedFrame`, `🧭️frontier/🦀️.rs`). Each field holds `up`, the frame below which it was pushed; the root cursor (`Record`, `Option`, `Box`) holds a `Frontier` with `top`, an address `anchor`, `pending` and `rooted`. No allocation, so the heap equals receipt law is kept; pushes and pops are pointer writes.
- `RetainedCloneCursor::frontier_link` (advance) and `frontier_close_link` (close) name the one field a cursor forwards its next turn to (record: planned row `4g`; option/box: child in route 0 or 11). `Frontier::settle` after every quiescent root turn pops frames the parent no longer forwards to and pushes the frames the top now forwards to: constant per structural step, amortized O(1) per turn.
- A root turn resumes at `top`: `frame_resume` / `frame_resume_close` run the same admitted body the chain would (`advance_admitted`, `close_reply`) with `reply.progress()`, so grant, depth quote and work admission are frame-local: `select_admitted` quotes only that frame, `turn_available` checks only that frame. Close quotes still add no depth per field.
- Resumable contract kept: a reply left open below the top sets `pending`; the recovery call enters the same frame with `recover=true`. A root with its own open `route`, a closing/spent root, a moved root (address `anchor` differs) or any error falls back to the unchanged recursive protocol and rebuilds lazily. Only a cursor driven directly by its caller (`advance_into`, `selected=None`) is `rooted`; nested cursors never keep a stack. `begin_close` resets the stack so cancellation at any point continues on the same bounded close.
- Caller API unchanged: new defaulted trait methods only; field `advance_selected_into` split into `turn_available` + `advance_admitted`/`recover_admitted`; `embedded_birth_work` 7 to 8 (new `up` field).

## Numbers (unoptimized test profile, one thread, loaded host)
| test | before | after |
|---|---|---|
| `recursive_depth_envelope_accepts_boundary_and_rejects_the_next_box` | 61.4 s | 1.4 s |
| `recursive_partial_copy_cancels_within_the_declared_depth_envelope` | 42.3 s | 2.0 s |
| `unit_generic_enum_and_recursive_records_remain_grant_bounded` | 19.3 s | 0.34 s |
| all 14 existing `retained_clone_tests` | 93 s | 7 s |

Frames entered or quoted per turn (worst turn, new law test, same record under the same grants):
| depth | advance before | advance after | close before | close after |
|---|---|---|---|---|
| 4 boxes | 12 | 4 | 4 | 1 |
| 64 boxes | 183 | 4 | 61 | 1 |

Depth-64 to depth-4 ratio: advance 15.3 before, 1.0 after; close 15.3 before, 1.0 after.

## Tests
- New corpus law `recursive_copy_turn_cost_is_constant_in_nesting_depth` (store `retained_clone_tests`), data in `🧪️tests/🧫️fixtures/🧭️frontier-turn-cost/🔣️.json` (depths 4 and 64, limit 12 frames, ratio at most 2), counted with the public `frame_observation` (no clock). It fails on the old protocol (183 > 12) and passes now.
- `semio-os-store-tests-01 --lib retained_clone_tests`: 15 passed (14 existing plus the new law). Whole `semio-os-store-tests-01 --lib`: 66 passed, 0 failed (8.7 s).
- Oracle: the existing serde/Clone oracle comparisons in the same tests still pass with the frontier engaged.
- The retained-clone contract and engine crates are not workspace members, so `cargo test -p` refuses them; their cfg(test) suites could not be run in isolation. Their code compiles and is exercised through the store crate.

## Open
- Quotes `close_demands`/`next_close_*` and original-control probes (`requires_original_control`) still walk the chain when called by an outside caller; the turn itself no longer does.
- Close of a root with a stack built only after `rooted` (a cursor never advanced directly) uses the recursive close.
- Soundness note: `FrameRef` is a raw pointer valid only while the exclusive root owns the tree and has not moved (guarded by `anchor`) or begun releasing; frames are popped before their parent releases them.
