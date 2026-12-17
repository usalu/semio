# ws40: editing mesh and analysis settings while an analysis runs (2026-12-15)

## Result in one paragraph
Natively (the real guest, the real typed-operation admission and the host job pump of the editor test harness) a mesh or analysis edit is NEVER refused while an analysis or adaptive loop runs, in 2D and in 3D, also not while the initial analysis of the Demo runs. The edit is accepted as an event, the running job is cancelled through the existing reconcile/cancel lane (new revision -> `reconcile_effects` cancels the current job, `SpawnJob` for the new revision) and the new analysis runs on the new values. So the browser symptom (fields snapping back to 5 and 3 under a warning marker, Enabled stays off) is NOT in the Rust app or session; it lives in the wasm host/bridge path, which has no native harness. One concrete bridge defect was found and fixed (below); it is unverified in the browser.

## Where commands could be refused (searched)
- App: `set-mesh-settings`, `set-analysis-settings` handlers: no running-state check. Refusals only for range/value/field (`fem2d.mesh.invalid|value|field|nothing`).
- Session: `reconcile` (`💼️job-bridge-and-live-mount`): a new revision cancels the current job (`Effect::CancelJob`) and spawns a new one; the only wait is a full retiring table (retried every poll). `MountedState::step` cancels itself when its snapshot lease no longer matches the commit authority. The `supersede_epoch` is for whole-document replacement only.
- Admission: `settle_registered_typed_operation` publishes the edit; no busy gate.
- Framework guest: `admit_input_wit` -> `admitted_input::admit` refuses a wire with `Returned` when the single input slot is occupied or an output is held (`outputs_held`). That is the only "busy" input refusal in the guest.
- Bridge (TS, `component-bridge-source`): `poll` (which carries commands) runs `admitWire` -> throws `original-turn.input-refused` on that refusal. `exclusive` materialised held job outputs only below LOW WATER of the stock (`originalSource.lowWater && heldJobs.length>0`), so a poll arriving while a job output was held but the stock was healthy hit the guest's busy refusal and the poll (with its command page) failed.

## Fix landed
1. Bridge (`🧰️framework/.../🌉️component-bridge-source/🟦️.ts` line 204): a dispatch (poll, job start) now materialises held job outputs out of the guest whenever any is held, not only below low water, so a command is never refused for a held job output. The succession bun suite (`🧪️tests/🔁️succession`) passes 10/10. NOT verified in the browser; the wasm agent verifies with `mesh.edit-while-running`.
2. Validation message (replaces the bare marker): a value typed into a panel row outside its range is refused with a new code carrying `{field}`, `{value}` and `{range}` (`[1, 10] ∩ ℤ` for whole rows), en and de notices:
   - `fem2d.mesh.range`, `fem3d.mesh.range`, `fem2d.analysis.range`, `fem3d.analysis.range`.
   - Range source: `semio_s_fem_app_surface::mesh_panel_spec::{mesh,solver}_range_violation`, the same spec table the panel rows use, so message, row description and bounds cannot drift.
   - The row's existing labelled `error` (`Field` renders it as `role="alert"` text) still shows a stored out-of-range value.
3. A command that can only be applied later: none exists in the app (no non-interruptible commit refuses a settings command), so there is no queue to add; the superseded job retires through the existing close lanes.

## Tests (new)
2D `✍️edit-while-running` (in `editor_app_2`, mounted by `🔁️results-settle`), 3D `✍️edit-while-running` (in `editor_app_2`, mounted by the results window unit file):
- adaptive target error and iterations edited while the loop runs: accepted, old loop cancelled and retired, new loop spawned, the Mesh panel reports the new target and the new pass limit (2D, 3D);
- the same two edits overlapping (both typed operations in flight, published between host rounds) (2D);
- mesh Enabled, target 1 and iterations 2 typed while the INITIAL Demo analysis runs: all applied, none snaps back, loop runs on them (3D);
- a load edited while the static solve runs: accepted, superseded solve retired, new solve spawned; 2D compares the settled results with those of a document that had the new load from the start, 3D reads document, job ledger and caption (the 3D scene is not numeric);
- range refusal params + en/de notice text (2D and 3D, `set-mesh-settings` tests) and analysis range codes.
Changed existing expectations: named-field out-of-range values now answer `*.range` instead of `*.invalid`/`*.value` (`adaptive.passGrowth 0`, `maxElements -3`, `residualLimit -1`).

## Files
- `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🕸️mesh-panel/🔢️spec/🦀️.rs` (range helpers)
- 2D/3D `🎮️commands/🕸️set-mesh-settings`, `🧮️set-analysis-settings` (+ unit tests); notice tables `◻️2d/.../🎛️play-app-editor/🦀️.rs`, `🧊️3d/.../🖥️play-app/🦀️.rs`
- tests: `◻️2d/.../✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs`, `🔁️results-settle/🦀️.rs` (mod line), `🧊️3d/.../🧪️tests/✍️edit-while-running/🦀️.rs`, `🔬️app-2/🦀️.rs` (`dispatch_unsettled`), 3D results unit file (mod line)
- framework: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts`

## Not reproduced / open for the browser agent
If the symptom survives the bridge fix: also check (a) the poll that carries the command page failing for another `original-turn.*` reason (look for `input-refused` in the console), (b) the number input resetting its local text to the committed value while the command waits behind a job step (an optimistic-value gap in the shared `Input`, not changed here), (c) `noteShellCommand` is not deferred by ws32 (open item in ws32-original-stock.md).

## Test counts and what was NOT run
- New laws green (debug, lane m13): 2D `editor_app_2` edit_while_running 3/3; 3D `editor_app_2` edit_while_running 3/3 (incl. the initial-analysis law). Bridge succession bun suite 10/10 with the bridge change.
- Command-unit tests of the new range codes (2D and 3D set-mesh-settings, set-analysis-settings) were edited but NOT compiled/run: the 2D `editor_app` target did not compile because of a peer change (`progress_stage` missing in the model-window unit tests, lines 122 and 157), and the release run of the full suites (3D editor, 3D session, 2D session, panels, app-surface) never got past the dependency build: after one rustc STATUS_ACCESS_VIOLATION the rebuild ran at about one crate per three minutes under fleet load and was stopped. Run `ws40-suites.sh` (release, lane m13 inside `ws40-ct.sh`) when the machine is quiet.
- The House-scale 3D tests were not run (need that release run).
- Lane m13 and `🗑️generated/ws40` were deleted at the end.
