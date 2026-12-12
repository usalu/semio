# FEM drag latency: marquee, lasso, gumball (2026-12-11)

Ticket `26/11/22/GET-FEM-PLUGIN-WORKING-END-TO-END`. Probe: `matrix-v3/dg-probe.mjs <2d|3d> <marquee|lasso> [quick]` (pointer events and guest command enqueues on one page clock, first selection effect via `window.__fx`, production React, round-8 wasm, machine under cargo load).

## 1. Profile: which step gates

2D marquee, 12 moves, one drag (times in ms on the page clock, `down` = 0):

| step | real drag (40 ms between moves) | quick drag (16 ms) |
| --- | --- | --- |
| `canvasPointerDown` enqueued | 7 | 7 |
| `canvasPointerMove` seq 56/59/62 enqueued | 470, 731, 996 | 621, 942, 1286 |
| pointer release (`pointerup`) | 1002 | 1006 |
| `canvasPointerUp` enqueued | 1241 | 1503 |
| first selection effect (Inspection) | 1919 | 2201 |
| release to first effect | 917 | 1195 |

Reading:
- Every guest command is one serialized turn of 250-470 ms (the typed-command floor, `fem-pick-pipeline-2026-12-11.md`). The press and each batched move are separate commands, one in flight at a time (lane), so a drag leaves 1-3 moves queued.
- **The release is the gate, in two parts**: (a) the `canvasPointerUp` is enqueued only after the in-flight move turn returned (240 ms late in the real drag, 500 ms late in the quick one); (b) the up command itself then costs a full turn (about 680 ms here: the hit test, the `interactionSelect` effect and the window refresh `partial_window_refresh` on top of the effect's own scope).
- The matrix harness hides (a) for marquee/lasso (`stable()` before `up`), which is why `2d.sel.marquee` showed 439 ms; the tiny marquee (down, 2 px move, up without a wait) shows both parts: 770 ms.
- Per-move cost: the marquee rectangle was drawn by the GUEST (overlay layer per `canvasPointerMove`, window refresh per batch), so the preview lagged a turn behind the pointer and every batch cost a full turn.
- Gumball (2D and 3D): the preview is already local (2D canvas ghost since 12-10, 3D gizmo pose), but both guests asked for `liveDispatch`: every pointer move streamed a `phase: stream` command (one guest turn each, 250+ ms), and the `commit` on release queued behind them. The first draw measures 4-48 ms because the ghost is local; the document only moves after the commit turn.
- 3D marquee: the preview is local (`marqueePath` state) but (1) every pointer event was a React state update plus a full marquee hit test (not per frame), and (2) the instance under the moving pointer published `interactionHover` per entity entered (coalesced, one in flight) so a hover turn was in flight at release, delaying the single `interactionSelect`.

## 2. Fixes (root cause)

Contract (domain-neutral, declared by the utility in the canvas `meta` layer, next to `leftDragPans`/`releaseAfterMove`): new field `localDrag: "rectangle" | "lasso"`: "the host previews this drag itself; no press and no move reach the app, the one release carries the whole path".

TS (live on reload; old wasm declares nothing, so the old behaviour stays until the wasm lands):
- `Canvas2dHost/👆️pointer-lane`: `createFrameCoalescer` (one run per animation frame), `localDragPath` (rectangle = two corners, lasso = polyline decimated to 512 with both ends kept), `decimatePath`; `begin` of a local drag sends nothing, the `end` command `canvasPointerUp` carries `path`.
- `Canvas2dHost/🗂️layers-session`: adopts `localDrag` from the meta layer; a local drag paints its rectangle or polygon in the canvas frame of the pointer (`drawLocalDrag` in `🖍️layer-paint`), repaints per animation frame (not per event), sends one release with the path, and a cancel sends nothing. `setGestureGhost` (2D gumball ghost) now repaints per frame as well (a cleared ghost paints at once).
- `World3dHost`: the marquee path grows once per animation frame (`createFrameCoalescer`, imported from the Canvas2dHost lane module), and no hover is published while a marquee/pick press is down (`offerHover` guard), so nothing is in flight at the release.

Rust (needs the wasm):
- `canvas-gesture`: new `pointer_release` (self-contained gesture from the carried path; asks for no refresh: the applied selection declares its scope and the host clears its own preview), shared `finish_gesture`; `FEM2D_RELEASE_PATH_MAX = 512`; `fem2d_canvas_meta_utility_layer` declares `localDrag` for marquee and lasso.
- `canvas-pointer-up` gets `path` (`#[value(default)]`, parsed in `play-app-editor` like `samples`).
- Gumball meta (2D `liveDispatch`, 3D `gumballLiveDispatch`) is now `false`: the host previews the drag, the release is ONE one-shot pose delta (the existing non-live path of `canvas2dGumballRelease` / `worldGumballStep`). The results window no longer re-solves during the drag (documented trade: preview is shell-local by request).

## 3. Laws

TS (vitest, `matrix-v3/dg-vitest.config.mjs` and `dg3-vitest.config.mjs`, registered in the targets config):
- new `Canvas2dHost/🧪️tests/🧲️local-drag` (9 laws): a declared rectangle sends nothing on press and 20 moves and ONE `canvasPointerUp { path: [press, release] }`; a lasso sends its polyline press first, release last; a click under the utility sends a two-point path; a cancel sends nothing and frees the lane; N moves of a frame paint once per animation frame; the gumball ghost paints per frame and a cleared ghost at once; `localDragPath`/`decimatePath` (5000 points to 512, ends kept, order kept); `createFrameCoalescer` (request x3 = one run, flush, cancel); `drawLocalDrag` paints the rectangle and the polygon.
- new `World3dHost/🧪️tests/🧲️marquee-frame`: 40 pointer moves of a marquee schedule exactly one animation frame, a move without a press schedules none, and no hover is dispatched around the release.
- stay green: `gesture-sample-lane`, `gumball-ghost`, `input-ledger`, `input-contract` (5 files, 114 tests, 2D) and `marquee-abort`, `multi-touch`, `component`, `gumball-cumulative`, `engagement-pointer`, `marquee-frame` (6 files, 44 tests, 3D).

Rust (native lane `C:\t\dg`, `-j 2`, RUST_MIN_STACK 134217728): see section 4.

## Browser (TS only, old wasm)
- Boot: `boot2d-probe.mjs` reaches `Converged · 23 / 512`; 3D `rs-boot3d-probe.mjs 3d` reaches `Case: dead` (both with the TS changes live).
- 3D marquee probe after the TS change: ONE guest command is enqueued during the whole drag, at the release (before: hover commands per entity entered); release to first selection effect 1123 ms on a machine running two cargo builds and a peer matrix run (that single `interactionSelect` is the typed-command floor of `fem-pick-pipeline-2026-12-11.md`, not shortened here).
- The 2D marquee/lasso/gumball rows need the republished wasm (declaration `localDrag`, `path`, `liveDispatch: false`); with the old wasm the shell keeps the old protocol, so nothing regressed. `run.mjs` was not run: a peer's `run.mjs 3d` was running the whole time.

## 4. Rust laws (native lane `C:\t\dg`, scripts `dg-test.sh`, `dg-check.sh`; lane deleted)
New laws (all pass):
- `canvas_gesture::a_release_carrying_the_whole_path_selects_what_press_moves_and_release_selected_without_a_refresh` (marquee and lasso: the carried path selects exactly what down + move + up selected, asks for no refresh, leaves no gesture). It failed first (the carried path built a gesture without its press point, so nothing activated and the release picked); fixed in `pointer_release` by seeding the press, then green.
- `canvas_gesture::a_release_carrying_one_point_picks_at_it`, `a_release_carrying_a_path_under_a_non_selection_utility_does_nothing`, `the_meta_layer_declares_the_drags_the_host_previews_locally`.
- 2D `gumball::the_gumball_meta_layer_asks_for_no_live_dispatch`; 3D `fem3d_selection_json` record test (`gumballLiveDispatch:false`) in `🕹️interaction/🧭️gumball` (green) and the model-window record test (edited, not runnable, see below).

Suites:
- 2D `semio-s-artifact-fem-2d-editor-interaction --lib`: 43 passed, 0 failed.
- 3D `semio-s-artifact-fem-3d-editor-interaction --lib`: 26 passed, 0 failed.
- 2D `semio-s-artifact-fem-2d-editor --test editor_app`: 156 passed, 0 failed, including every `command_cost::` law (hover, plain click, pick phases, camera, edit, interaction verb).
- 3D `semio-s-artifact-fem-3d-editor --test editor_app`: 129 passed, 2 failed: `command_cost::a_camera_commit_costs_a_bounded_window_config_write_independent_of_the_document` (setCamera 1270 items, ceiling 1250) and `a_single_entity_edit_costs_its_delta_and_not_the_document` (addNode 605 items, ceiling 585). Neither path touches a gesture or a gumball record; the cost table of both shows `store-replacement.quote` maintenance units, i.e. the peers' uncommitted store-replacement/retirement work in the framework tree (the 2D twins of both laws pass in the same run). Not caused by this change; the ceilings are the pick-pipeline owner's to re-pin once that framework work settles.
- 3D `semio-s-artifact-fem-3d-editor-model-window --lib`: not runnable: a peer's `🎚️config/🧪️tests/🔬️unit` does not compile (`Fem3dModelWindowConfigPatch::replacing` now returns a boxed patch). The one-line expectation I changed there (`gumballLiveDispatch` false) type-checks with the rest and is covered by the interaction crate law above.
- Peer breakage met while building (waited out or retried, nothing of theirs edited): `OriginalJobReturnOrigin::admission_phase`, `ui-contract-builder` `presentation`, `plugin-window-transient` carrier text, `semio-plugin-testing-laws` (`load_paged_document`, `laws::take_*`), `semio-os-store-document`, `value-retirement::coalesce_cold`.

## 5. Not done / needs the coordinator
- Republish the wasm (descriptor for `canvasPointerUp.path`, meta `localDrag`, gumball `liveDispatch:false`), then `node matrix-v3/run.mjs 2d --only sel,gumball,util` and `3d` (not run: a peer's `run.mjs 3d` was running for the whole session and the served wasm is the old one). Expected: marquee/lasso/tiny release is one command with nothing in flight (the up command alone is the typed-command floor, about one pick); gumball move/rotate/scale commit is one one-shot command.
- The floor itself (783 items per typed command, `fem-pick-pipeline-2026-12-11.md`) is unchanged: a release can no longer be delayed by queued moves or hovers, but it still costs one command turn. Getting a single drag effect under 300 ms on a loaded machine needs the framework short path for typed operations, or a local selection preview in the shell (needs the hit test in TS, not done).
- The 3D live gumball preview of the results window (re-solve during the drag) is gone by request; the results window re-solves after the commit.
- Changed files: `Canvas2dHost/👆️pointer-lane`, `🗂️layers-session`, `🖍️layer-paint`, `🧪️tests/🧲️local-drag` (new), `World3dHost/👆️pointer-and-drop/🔶️active-utility`, `👇️hover-and-placement/🔶️active-utility`, `🧪️tests/🧲️marquee-frame` (new), `🎯️targets/⚛️react/🧪️tests/🎚️config`; FEM 2D `canvas-gesture` (+ unit tests), `canvas-pointer-up`, `play-app-editor`, `command-cost` and `canvas-pointer-down` test literals, `gumball` (+ unit test); FEM 3D `interaction/gumball` (+ unit test), `commands/gumball` doc, model-window test; ticket: `matrix-v3/dg-probe.mjs`, `dg-vitest.config.mjs`, `dg3-vitest.config.mjs`, `dg-test.sh`, `dg-check.sh`.

## 6. Follow-up round (coordinator items 1 to 3)

### (1) Selection effect without waiting for the guest: shell-local preview, guest reconciles
Chosen over a framework short path: the typed-command floor sits in the instance dispatch, inline-interaction and retained-command files that peers are rewriting right now (uncommitted diffs in `typed-command`, `inline-interaction-and-latest-wins`, `full-operation`, retirement). A shell-local preview touches none of them and needs no wasm for the 3D half.
- Contract: the canvas `meta` layer declares `localSelect: true` for direct select, marquee and lasso (Rust `fem2d_canvas_meta_utility_layer`; law `the_meta_layer_declares_the_utilities_whose_selection_the_host_previews`, written, not yet run).
- New `Canvas2dHost/🎯️local-select`: pure hit test (point layer before line, 8 px tolerance), region test (enclosing keeps wholly-inside lines, crossing keeps touched ones), pending shapes and painter. The session marks the covered layers pending in the call of the press (plain click, modifier press) or of the release (marquee, lasso), paints them in the next frame, and drops them when the app's selection overlay (the set of overlay layer ids) changes or after 1.5 s. The guest selection stays the truth; the preview dispatches nothing.
- 3D picks reuse the marquee's commit hold: an instance click marks the merged selection pending (`mergeMarqueeInstanceIds`) before `interactionSelect` and releases it when the selection matches, or 250 ms after the command settled.
- Laws (new suite `🎯️local-select`, 7 tests; 2D set 121 of 121, 3D set 44 of 44): hit priority and tolerance; region test equals `d3-polygon` `polygonContains` on 200 random points; line enclosing and crossing; pressed node pending in the same call and dropped on overlay change; time-to-live; a marquee release marks its ring and stroke. The 3D pick preview has no dedicated law.
- Honest measure: the canvas shows the selection within one frame of the press or release. The Inspection list and the guest-confirmed state still arrive after one command turn (floor unchanged), so matrix `sel` rows, which time the Inspection selection, will not move; harness not changed.

### (3) 3D model-window lib test compile
Fixed: `Fem3dModelWindowConfigPatch::replacing(&base)` is no longer boxed in `Fem3dModelWindowConfigUpdate`; the test dropped its `Box::new`. Not re-run (build blocked, below).

### (2) command_cost overruns (3D 1270 and 605, 2D 1263, 605 and retirement phase 88 vs 74): NOT done
- Finding: not from this ticket's files. The 3D top turns are `maintenance.store-replacement.quote` (113, 63, 71 items) and the 2D retirement phase grew from 74 to 88 items with the new bounded inline cold run in `OriginalRecordRetirement::step` (framework `value/retirement/record/original`, `COLD_RUN_STEPS = 16`, nested effects, `ordinal` now also advances on plain `Progress`). Each nested step pays its own header-release receipt, so batching sixteen steps no longer saves the per-step item. Cheaper form: one cold run charges one receipt (sum the byte progress, count the item once) and keeps the old `Progress` ordinal rule. Not applied: that function is under concurrent edit by two agents and I could not build a lane to measure a change against the ceilings.
- Build blockers this round: `semio-s-artifact-fem-2d-results-state` (a peer is moving `transient` out of that crate: its `🎚️config` still names `semio_s_artifact_fem_2d_results_state::transient`, which it cannot see) and earlier `value-retirement::coalesce_cold`. I edited no peer file, so there are no backups in `C:\t\sync-backup-2026-12-11\agent8`.
- To finish: after the results-state move lands, run `dg-test.sh 3d ... -- command_cost --nocapture` with `SEMIO_COMMAND_COST_TRACE=1`, read the retirement rows, and apply the one-receipt cold run in `step`.

Lane `C:\t\dg` deleted. Browser rows not run: the round-9 publish has not happened.

NOT READY: (2) command_cost overruns diagnosed but not removed, and (3) edited but unverified, because the peers' results-state refactor blocks the native build

