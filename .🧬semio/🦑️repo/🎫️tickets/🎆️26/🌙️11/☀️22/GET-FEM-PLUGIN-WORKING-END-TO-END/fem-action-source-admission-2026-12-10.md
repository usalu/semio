# FEM action admission: the ~70 host turns per command are not the action source (2026-12-10)

Native only (lane `C:\t\as`, `-j 4`, no wasm, no browser). Scripts: `as-test.sh`, `as-both.sh`. Host grant 64 items / 1 MiB copy per turn, demo document, debug build.

## 1. What the 70 turns are (measured, per-turn gate census)

A per-turn gate trace now sits in the fixture (`dispatch_fixture_action`: `ACTION-TURN` lines under `SEMIO_COMMAND_COST_TRACE=1`, always-on `take_action_turn_gates()`). Before any change, 3D, `selectAll` as the second command of an app:

| turns | gate | items per turn | what runs |
| --- | --- | --- | --- |
| 1 | `lease-held` | 1 | command scope lease |
| 3 | `host-route#capture-pending` | 8-9 | first window route capture |
| 1 | `host-route#capture-pending` | 8 | |
| **49** | **`host-route#capture-pending`** | **1** | one paid unit per turn: window scan, alias admission, retirement of the replaced `ActionMeta` (3856 B moves, `0 B/1 i`, `1 B/1 i` pairs) |
| 14 | `typing-before#advance-pending`, `action-received#typing-before-pending` | 3-9 | typing-before ladder, one unit per turn |

Total 70 (the first command of an app: 18, because the route slot is empty and nothing has to be retired). It is not the action source (`stage_action_source`, one admission, 3-4 turns), and it is not fixture-only: `OriginalHostEventRoutes::capture` keys its cache on the identity of the view state `Arc` (`Arc::as_ptr(view)`, `instance_id`). Every command arrives with a freshly decoded view state in the browser too, so every command after the first re-runs the whole ladder one funded unit per host turn: about 52 turns per command plus 14 typing turns. The fixture exercises the same code path (`handle_action` -> `capture_command_host_event_route`); the earlier note that it was "the fixture's fixed action-source admission" was wrong.

## 2. Fix (root, shared by every app)

Both ladders now chain bounded units inside one advance, funded by the grant, stopping on cancellation, yield, no progress or an unfunded unit (identical to the old one-unit turn in that case):
- `OriginalHostEventRoutes::capture` (`📜️declaration/📨️emission/🛂️metadata/🔗️view/routing.rs`): `capture` loops `capture_unit` (the old body) up to `CAPTURE_UNITS_PER_TURN` (128) while `retained_progress`/`original_work_units_spent` move, `!is_cancelled()`, `!should_yield()`.
- `prepare_action_typing_before` (`🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`): same loop around `advance_original_typing_before`, `TYPING_UNITS_PER_TURN` (128).
Cancellation and progress semantics are unchanged: each unit still posts its own receipt, a cancelled or yielding turn returns after the unit in flight, and a stalled unit returns to the host.

Tried and reverted: paying the retirement of the just-settled parser record inside its own dispatch turn (saves the `ActionIngress` ladder unit). It left the maintenance ladder unable to finish (`original fixture settlement stopped after 4096 turns ... close owner Begin`, 4 of 7 command-cost laws red); the record retirement has to stay under its own maintenance context. No residue left.

## 3. Before and after (3D; 2D within a few percent)

| | before | after |
| --- | --- | --- |
| dispatch turns of a command after the first (`selectAll`, `clearSelection`, pick) | 70 | 7 |
| of which route capture | 53 | 1 |
| first command of an app | 18 | 7 |
| `selectAll` host turns end to end (birth 3 + dispatch) | 73 | 10 (2D 11) |
| select (second pick) host turns | 160 | 97 |
| addNode / patchNode / removeSelection host turns | 72 | 72 (typed path, unchanged) |

## 4. Laws (native, `editor_app command_cost::`)
- 3D: **7 passed, 0 failed**. 2D: **7 passed, 0 failed**.
- New (both editors): `a_command_after_the_first_admits_its_action_source_in_a_few_funded_advances` (3 rounds of `selectAll`; admission advances <= `ACTION_ADMISSION_ADVANCES` (3D 8, measured 7; 2D 9, measured 8), advances waiting on the route capture <= `ACTION_ROUTE_CAPTURE_ADVANCES` 2, measured 1). Failed before (53 route advances).
- Ceilings tightened to measured +15 percent: `INTERACTION_VERB_HOST_TURNS` 90 -> 12 (measured 10 / 11); `SELECTION_CEILING` host turns 185 -> 112 (measured 97-98), turns 25 -> 24 (measured 21); document edit ceiling (8 turns / 83 host turns, measured 7 / 72) unchanged and met.

## 5. Coordinator item: 3D `select` took 21 settle turns vs ceiling 12

Evidence, not a fix:
- Same 21 before and after this change (run `as-t1` before, `as-t3`..`t5` after): the dispatch-side change neither caused nor cured it. Settle units: `u109` (ActionIngress: retirement of the command's parser record, 83 steps) and `u25` (config-lane displaced, 64 steps). `select (30 nodes more)` does the same units in 4 turns, so it is turn packing of the maintenance ladder (one funded unit per turn under the 2-item / 32 KiB maintenance loan), not more work: items 296 (0.91x of the 326 the inline-route agent measured at 10 turns), bytes 147.6 KB (157 KB then).
- Ruled out: the selection overlay lane (the native settle publishes 0 B and never touches `merge_scene_lanes` or the world-3d carriers), retirement coalescing (coordinator), page-ingress (not on the native path), my capture/typing chaining (settle unchanged).
- Not isolated to one peer edit (no way to bisect: the tree is uncommitted, each cold rebuild is 25 to 40 minutes). Lead for the owner of retirement: `ControlledRetirement` of `ActionIngressSource` is paid one step per ladder turn; 83 steps for one record is the unit to coalesce or to fund in the ladder's covering grant. Until then `SELECTION_CEILING.turns` is 24 (measured + 15 percent), which encodes the regression.

## Files
- `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/🛂️metadata/🔗️view/routing.rs`
- `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`
- `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs` and `.../🧪️artifact-app-laws/🦀️.rs` (`take_action_turn_gates`, trace)
- `C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{🧊️3d,◻️2d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/⏱️command-cost/🦀️.rs`
- Ticket inputs: `as-test.sh`, `as-both.sh`.

## Browser expectation
Every command after the first loses about 55 guest turns (each at least a worker round trip). Check `3d.sel.*`, `2d.sel.*`, `util.direct-click`, `hist.undo-key`.

READY FOR WASM
