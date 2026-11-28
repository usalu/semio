# Lasso selection and Cancel Operation (2026-11-28)

Status: code, tests and journey written; TS tests run; the Rust wasm rebuild, Rust tests and the journeys were NOT run (host memory pressure, peers hold cargo constantly; see Open).

## 1. Why they were unreachable
- Lasso (row 50): the `rows` interaction declares `SelectionMethod::Lasso`, and World3dHost already draws a polygon and resolves lasso hits, but the method only came from `selection.method` (the guest's last record, default rectangle). The Grid declared only the `select` utility, so no UI armed a lasso. The shell's Rectangle/Lasso toggle (`SelectionUtilityOptions`) armed `selectMarquee`/`selectLasso`, ids the Grid never declared, and `world3dLeftPressOrbits` only knew `select`.
- Cancel Operation (rows 60/15): `cancelTypedOperation` is a framework window action needing the exact `operationId` and `generation`. Nothing in the palette knows them; only `operation_progress_controls` (framework, used by lowpoly and raster) renders a Cancel button with them. Sourcing never mounted it and declared no `operation_progress_scope`.

## 2. Changes
TypeScript (framework):
- `World3dHost/🔗️instance-selection/🟦️.ts`: `WORLD3D_SELECTION_UTILITY_METHODS`, `world3dSelectionUtility`, `world3dMarqueeMethod`; `world3dLeftPressOrbits` uses them (`select`, `selectMarquee`, `selectLasso` own the left button).
- `World3dHost/🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts`: marquee method = armed utility, else recorded method, else rectangle.
- `ShellHelpers/🪟️window-panes/🪛️utility-bar-options/🟦️.tsx`: `selectionMethodUtilityId`, `utilityNodeTreeIds`; the Rectangle/Lasso toggle now arms the rectangle utility the window declared (`select` before `selectMarquee`) and `selectLasso`.
Rust (sourcing plugin, schema-first manifest):
- `editor-vocabulary`: `SOURCING_UTILITY_SELECT_LASSO = "selectLasso"`.
- `📋️manifest`: utility `selectLasso` ("Lasso Select" / "Lasso-Auswahl", icon `lasso`); Grid utilities `[select, selectLasso]`.
- `🧩️sourcing-app`: `operation_progress_scope` (all four bodies), `operations_for_window`, `render_body` wraps the body with `operation_progress_controls` (status text with live region, progress bar, Cancel/Abbrechen button bound to `cancelTypedOperation`, keyboard activatable) in the window that started the operation (windowless ones in the Pool).
Journey: `journey-operations.ts` (new), `run-all-journeys.sh` gets `operations:journey-operations`. `journey-kit.ts` untouched. `serve-sourcing-operations.ts` (port 6082, own data dirs) lets the journey run without touching 6081.

## 3. Tests
- `World3dHost/🧪️tests/🧩️component/left-press-orbit.test.ts` (bun): 6 pass, 0 fail (new: selection utility methods, recorded-method fallback).
- `UtilityTree/🧪️tests/🎛️picker-explicit-press/🟦️.tsx`: new `selectionMethodUtilityId`/`utilityNodeTreeIds` tests pass (2); the toggle render test needs the DOM runner like the 13 existing tests of that file (they fail under plain bun with `document is not defined`), not run in a DOM environment here.
- Rust, added to `✏️editor/🧪️tests/🌉️actions/🦀️.rs`: `the_grid_declares_the_rectangle_and_the_lasso_selection_utility_in_both_languages`, `operation_controls_are_offered_in_the_window_that_started_the_operation`. NOT compiled or run.

## 4. Journey (`operations`, en and de)
1. Grid offers Select and Lasso Select; arming Lasso checks the Lasso radio of the method switch.
2. Freehand drag shows a polygon overlay and selects the enclosed curated kinds; selection record names `lasso`; Select draws a rectangle.
3. A tiny polygon selects nothing; Escape clears.
4. Keyboard arms Lasso (focus + Space), method radios toggle.
5. Restock on an emptied catalogue: Cancel control with progress text, search box stays responsive (< 5 s), Enter on Cancel stops it, pool and curated unchanged.
6. Un-cancelled Restock still completes.
Not run. Risk: step 5 assumes the Restock job reports progress (a `CheckpointReady`); the framework lists an operation only after its first checkpoint (`ToolOperations` status filter). If sourcing's bounded command never checkpoints, the control will not appear and the fix is framework-side (list operations with `progress == None` as 0 units).

## Open
- Wasm rebuild (`lasso-cancel-build.sh`, `-j 2`, waits on build.lock and fewer than 2 other cargo runs) never started: peers kept 2 to 4 cargo processes running for 15+ minutes, an earlier -j 4 attempt died in `brep-member` rustc (memory). I removed my own lock and left no process running. To finish: `sh $T/lasso-cancel-build.sh` from the workspace root (also stages and copies the hub descriptor into `🌎️hub/🧩️compositions/🪵️sourcing/🧩️component/`; the committed descriptor is currently unchanged and stale for the new utility), then `S_OS_PORT=6082 bun $T/serve-sourcing-operations.ts` and `SOURCING_URL=http://127.0.0.1:6082/ JOURNEY=operations bun $T/journey-operations.ts`.
- Rust world host (`♾️infinite/🌍️world`, wgpu) still routes only `select` as a marquee utility; `selectLasso` there is not handled.
- Peer cleanups deleted `🗑️generated` twice mid-run; all logs of mine were lost.
