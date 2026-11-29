# Shell regression 11-29 (3d matrix 162 -> 136 PASS)

Evidence: `🗑️generated/shellreg/r5.log`, `r6.log`, `r8.log`, `r11.log`, `r12.log` (3d targeted runs) and `2d1.log` (2d shell rows, run after the 2d matrix ended 05:34).

## Verdict per symptom

| Symptom | Verdict | Root cause |
| --- | --- | --- |
| 1 `shell.command-menu`, `shell.command-locale`, `resolveSyncTargetSession is not a function` | product defect (peer edit unfinished) | `command-bar/🔸️command` takes `resolveSyncTargetSession` from `useScopeState`, but `command-bar/🔶️scope` neither destructured it from `core` nor returned it. |
| 1b hidden follow-up: every app command run from the Command panel threw `view context rejected at command <id>: explicit supported preferences required` | product defect | `performInvocation` now gates the view context through `admitCrossingViewContext` (peer edit 11-28 22:15), but `onCommand` still sent the raw `session.viewState` (no locale, no terminology). Actions already used `resolvedTargetViewState`. |
| 1c hidden follow-up: Export/Import Document run from the Command panel failed with `exportArtifactDocument is performed by the shell, never by the program` | product defect | The apps now declare the document-transfer verbs as commands; only the input funnel (`shell-actions`) intercepts them, the Command panel sent them to the program. |
| 2 `shell.artifact-chrome` (Focus/Close covered) | product defect | `Panel` no longer published its occupied box (`publishShellChromePanelBox` was removed from `🖼️Panel/🟦️.tsx`, still present in HEAD). Without it the Model tab (`ModeDockTabsClear`) and every pane stayed at x=3 under the 300 px left panel instead of stepping clear (Model@303 before, Model@3 after). |
| 3 "palette item Add Node missing" (about 35 rows) | intended redesign, harness follows | `resolveWindowPaneActionsV1` keeps History-family verbs out of the window Actions pane (History rail owns them), and the FEM editors now declare Add Node/Bar/Frame/..., Remove Selection, Set Self Weight, Set Analysis Settings, Set Active Example, Export/Import Document as app commands (`app_command(..)` in `✏️s/🔌️plugins/🏗️fem/.../🚀️ui-helpers-and-app-assembly/🦀️.rs`, peer edit 04:28). They live in the Command panel (category Document/Transfer), Undo/Redo/Commit/Create Alternative/Switch Alternative in the History panel. The palette keeps selection, clipboard, transform verbs. |
| 3b `locator.click: Timeout 8000ms` rows | same redesign + harness state bugs | see harness changes below. |

## Product changes

- `🧰️framework/🛍️products/💻️os/.../🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx`: also returns `resolveSyncTargetSession`, `resolvedTargetViewState`, `documentTransferRef` from `core`.
- `.../🔎️command-bar/🟦️.tsx`: passes them to `useCommandState`.
- `.../🔎️command-bar/🔸️command/🟦️.tsx`: new picked props; command dispatch uses `injectActiveUtility(resolvedTargetViewState(session))`; shell-owned transfer verbs are performed by the shell before the program is called.
- `.../🏛️ShellHost/📨️program-invocation/🟦️.ts`: new `performShellOwnedTransferV1` (export/import archive, save/open natural file) next to `shellPerformsDocumentTransferV1`.
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx`: restored the panel box publication (layout effect, ResizeObserver, retract on close), identical to HEAD.

Tests next to the code (all pass):
- `.../🔎️command-bar/🧪️tests/🟦️.ts` (bun): scope returns `resolveSyncTargetSession`, returns every prop the command phase picks, command phase sends the resolved view context.
- `.../📨️program-invocation/🧪️tests/🟦️.test.ts` (bun): each transfer verb runs only its own transfer, other ids (including `toString`, `constructor`) stay with the program.
- `.../🖼️Panel/🧪️tests/🧩️component/🟦️.tsx` (vitest, appended region `PanelOccupancy`): an open Panel publishes its box, closing retracts it. Ran with the dom-components config and a 60 s timeout (2 passed); `repo test-file` kills it at its 15 s budget while the machine is loaded.

## Harness changes (`matrix-v3/`)

- `lib.mjs`: new verb surface resolution `verbSurface` (palette, then Command panel by label, then History rail row; switchAlternative uses the alternative row). `runAction` argument values are resolved before the surface opens (selecting a tree row closed the Command form), `verify.pre` runs before, the previously open side panel is restored after a command, the Command panel is closed after the run (try/finally), a hidden command list is revealed through `command.category.list`, all waits poll. `openPalette` no longer toggles an open palette closed. `importFile` uses the same surface lookup.
- `checks-core.mjs`: `win.reset-panels` clicks `command.os.os.resetDock` (a tree item now, not a button).

## Results

Before (11-29 03:00 run, same rows): shell.artifact-chrome, shell.command-menu, shell.command-locale FAIL; every palette row listed above FAIL.

After (targeted runs on 6087, 3d):
- shell.* 15/15 PASS (r5), including artifact-chrome (Focus=true Close=true), command-menu (missing=[]), command-locale, default-layout Model@303.
- PASS: hist.undo-key, hist.buttons, hist.command-log, hist.palette-undo-redo, del.palette-remove-selection, del.inspection-support, ckp.commit, ckp.create-alternative, ckp.switch-alternative, act.addNode, addBar, addFrame, addSolid, addSupport, addCombination, addMemberUdl, addLoadCase, setSelfWeight, setAnalysisSettings, clearSelection, selectAll, translateSelection, clip.copy-paste, io.export, io.import-probe-json, edit.load-member-wx, win.reset-panels.
- 2d (6086, after the 2d matrix ended 05:34): shell.* 14/14, hist.undo-key, del.palette-remove-selection, ckp.commit, act.addNode, act.clearSelection all PASS (`2d1.log`).

## Open

- `3d.ckp.checkout`: no surface offers Checkout Checkpoint (not in the palette, Command panel or History rail); History-family verb without a row, owner of the History rail redesign should say where it lives.
- `3d.act.setActiveExample`: the commands run, but switching to House ends in `retained surface render fault ... 1:fem3d-results ... SurfaceReconcileLimits max_nodes: 128 (items 4098, bytes 7197137)` and the results caption never solves (not a shell issue, renderer reconcile budget vs the House results surface).
- Not re-run (not in scope, different cause): res.*, del.inspection-{solid,loadNodal,combination,loadCase}, tree.analysis-row, view.per-window-state, remaining act.* rows (same surface logic, expected to pass).
- Latent: `✅️check-in-sync/🔶️host-mode` (`touchSpaceIndexArtifact`) still calls `handleCommand` with an unresolved `targetSession.viewState`; it would hit the same `admitCrossingViewContext` gate.
- A peer left a temporary `console.error("[DEBUG] admit ...")` with a broken string in `🔌️PluginRuntime/🖼️surface-refresh/🟦️.ts` for about 3 minutes around 05:07 (vite returned 500, 3d boot hang); it was fixed by the peer, not touched by me.

---

# Follow-up (coordinator items 1-3)

## 3. Latent: `touchSpaceIndexArtifact` unresolved view state - fixed
`✅️check-in-sync/🔶️host-mode/🟦️.tsx` now passes `resolvedTargetViewState(targetSession)` (live and background space-index session) to `handleCommand`, and the callback depends on the resolver. Test: `✅️check-in-sync/🧪️tests/🟦️.ts` (bun, 2 pass).

## 1. Checkout Checkpoint has no surface - product side done, needs the next wasm
- The History panel does not list checkpoints as rows (the view carries only commands, alternatives and `current_checkpoint_id`); a peer had already added the Actions row `framework.history.checkoutCheckpoint` in `🔌️plugin/⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs` (one line, 06:00, not in the published wasm). It sits beside Commit Checkpoint and Create Alternative, is a real tree item plus button (keyboard reachable, name from the EN/DE label `Checkout Checkpoint` / `Checkpoint auschecken`), enabled only while the replica is on a checkpoint, and the route checks out the current checkpoint when no `checkpointId` is given. A per-checkpoint row would need a checkpoint list in `HistoryView`, which does not exist; I did not invent one.
- Native law (new): `history_panel_offers_checkout_checkpoint_only_on_a_checkpoint` in `🔌️plugin/🧪️tests/🔬️app-panel-kit/🦀️.rs` - row and button built, both disabled without a checkpoint and enabled on one, EN and DE. Ran in private target `C:\t\sr`, `-j 3`: `semio-plugin-tests-04 history_panel`, 4 passed (log `🗑️generated/shellreg/native-history-panel.log`).
- Harness: `runAction` already resolves `framework.history.<id>` rows; `ckp.checkout` now commits first, waits for the row to be enabled and asserts the command log grows. Both `3d.ckp.checkout` and `2d.ckp.checkout` stay FAIL until the next wasm contains the row (the row is absent from the published wasm: "offered by neither palette, Command panel nor History").

**Needs the next wasm: yes (History panel row).**

## 2. House results `SurfaceReconcileLimits` fault - fixed at the cause in Rust, needs the next wasm
- Cause: the fault is `items 4098 > 4097` (nodes 52 <= 128 and bytes 7.2 MB <= 8 MiB were fine, the message only lists all three). Items are priced from the semantic census of the surface's strings; the one big producer is the `world3d` scene's `meshes_json`. `fem3d_solid_mesh_entries` emitted every vertex position, contour colour and face normal with full 17 digit `f64` text, so a deformed, stress-coloured House (8 solids) cost about 3x what the renderer (single precision) can use.
- Fix (`✏️s/🔌️plugins/🏗️fem/.../🧊️3d/.../🎬️scene/🦀️.rs`): declared precision for emitted mesh numbers: positions `FEM3D_MESH_SIGNIFICANT_DIGITS = 6`, colour channels and normals `FEM3D_MESH_UNIT_SIGNIFICANT_DIGITS = 4` (8-bit channel resolves 1/255, unit normal 1e-4) via `fem3d_mesh_number` / `fem3d_mesh_number_to`. No limit was raised.
- Native law (new, scene crate `🧪️tests/🔬️unit`): `deformation_does_not_inflate_the_emitted_mesh_bytes` (House with displacement and stress on every mesh node): no mesh number has more than 6 significant digits and the deformed solid meshes stay within 2x the plain ones. It fails without the fix (digits forced to 17: 648 819 bytes > 2 x 230 780) and passes with it (298 507 vs 208 067; the existing `solid_surfaces_share_positions...` law now compares against the rounded positions). All 9 scene tests pass (`C:\t\sr`, `-j 3`, `semio-s-artifact-fem-3d-scene`; log `native-scene-law.log`). The scene crate got `semio-s-artifact-fem-3d-io` as dev-dependency for the House builder.
- Caveat: the real surface total could not be measured natively; the reduction is about 54% of the solid mesh bytes. If the House results surface still faults after the next wasm, the next step is a producer-side bound with the census (`surface_subtree_items`, as `TreeWindows` does) that coarsens the contour colours or windows the solids; that needs the real reconciler.

**Needs the next wasm: yes (scene meshes).**

## Reruns (published wasm, 6087 / 6086)
3D `--only act.,hist.,ckp.,clip.,io.`: 35 PASS in the main run. Failures and causes:
- `ckp.checkout`: row not in the published wasm (item 1).
- `act.setActiveExample`: House surface fault (item 2); the rows after it in that run (`io.*`, `clip.cut-paste`) were polluted by the stuck House surface; `io.export`, `io.import-probe-json`, `io.import-archive`, `clip.copy-paste` re-run separately all PASS.
- `clip.cut-paste`: cut has no effect; FAIL already in the 11-27 baseline run (not a shell regression).
2D, separate runs per area (no `gumball.`): `ckp.commit`, `ckp.create-alternative`, `ckp.switch-alternative`, `io.*` (3), `clip.copy-paste`, `hist.undo-key`, `hist.command-log`, `act.addNode/addBeam/addMaterial/addSection/addSupport/addNodalLoad/addMemberUdl/addAreaLoad/addLoadCase/addCombination/setAnalysisSettings/setGranularity/translate/rotate/scaleSelection/unknown-reference-refusals` PASS. FAIL, all FAIL in the 11-27 baseline as well: `hist.redo-shift` and `hist.redo-y` (undo works, redo key does nothing in 2D), `hist.buttons`, `hist.palette-undo-redo`, `clip.cut-paste`, and the rows that go stale after those (`act.addBar`, `act.addRegion`, `act.setSelfWeight` picks a Section row instead of a Load Case, `act.clearSelection`, `act.selectAll`, `act.setSelectionMode`, `act.setResultDisplay`); `act.addBar` passes on a fresh 2D page. `2d.ckp.checkout` needs the wasm (item 1).
Disk note: `C:` hit 100% during the native build (rustc "no space on device"); I deleted only my `C:\t\sr`.
