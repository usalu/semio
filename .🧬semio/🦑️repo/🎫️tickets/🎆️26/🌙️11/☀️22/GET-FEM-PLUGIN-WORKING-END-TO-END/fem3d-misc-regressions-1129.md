# FEM 3D misc rows that regressed on the 11-29 02:53 build

Ticket `26/11/22/GET-FEM-PLUGIN-WORKING-END-TO-END`. Rows: `3d.del.inspection-*`, `3d.tree.analysis-row`, `3d.io.*`, `3d.view.per-window-state`, `3d.clip.*`, `3d.win.reset-panels`. Browser reruns used `matrix-v3/run.mjs 3d --only ...` on 6087 (no restart, no wasm run).

## Verdict per row

| Row | Class | Root cause | Now |
|---|---|---|---|
| `del.inspection-support`, `-loadNodal`, `-solid` | ORDER DEPENDENT, see "Own product defect" | each passes first in a fresh session (support 47 -> 46 in 2.5 s, loadNodal 2 -> 0 rows, solid 47 -> 46); the full-run failures came after a multi-mutation transaction (the node cascade of `del.inspection-node`) | PASS alone and in the order support, loadNodal, solid |
| `del.inspection-combination`, `-loadCase` | same defect, plus one design change | after a solid delete (or a node cascade) the next `removeSelection` is refused `dispatch-failed ... plugin.internal`. A load case that a combination names is now (correctly) refused `fem3d.remove-selection.load-case-referenced`, so `-loadCase` also depends on `-combination` having passed | PASS alone (combination 47 -> 46); FAIL behind a solid delete until the next wasm |
| `tree.analysis-row` | harness expectation stale, product changed on purpose | a peer removed the Analysis section from the Artifact tree in 3D and 2D (`panels/artifact/🦀️.rs`: `SECTIONS` 9 -> 8, unit test now asserts "no analysis settings row"). Modal Count, Buckling Count and Deformation Scale are read-only rows of the Inspection summary (ANALYSIS group), edited in the Results panel | check rewritten (3D and 2D): no Analysis tree row, the three settings shown in the summary, no editable spinbutton there. PASS 3D and 2D |
| `io.export`, `io.import-probe-json`, `io.import-archive` | dependent on the shell regression | Export and Import Document are now app commands in the Command panel; the Command panel threw `view context rejected ... explicit supported preferences required` and then `exportArtifactDocument is performed by the shell, never by the program`. Fixed in `shell-regression-1129.md` (1b, 1c) | PASS after that fix: export 1295 bytes, probe refused with notice and logged warning, archive restored with equal counts |
| `view.per-window-state` | harness (stale geometry) | the middle-button orbit drag ran from (500,600) to (560,650); in the narrower Model window of the new layout that point lies on the First Floor Slab, so the release selected the solid and the Inspection panel (which overlays the Results clip) changed: pixel diff bbox x 1212..1512 = the Inspection panel, not the Results camera. Orbit with the drag in empty space changes the Model image and leaves the Results image identical | drag start now derived from `modelClip` (75 % width, 120 px below the top) so it never starts or ends over geometry. PASS (`model d5856da1aa->3a6a3f2d50 results ff3605c842->ff3605c842`) |
| `clip.copy-paste` | dependent on the palette/command redesign | palette still lists Copy, Cut, Paste (palette keeps clipboard verbs); the earlier `locator.click` timeout was the collapsed Actions tab | PASS (copy 1.5 s, paste 2.4 s) |
| `clip.cut-paste` | same own defect as the deletes | in a run after copy-paste the Cut is refused `cut refused: dispatch-failed ... plugin.internal` (selection correct, `col_20_l`). Alone it passes (cut 102 ms) | PASS alone; FAIL behind a paste until the next wasm |
| `win.reset-panels` | dependent on the shell regression | Reset layout is now a tree item `command.os.os.resetDock` in the Command panel; the shell agent changed the check. In my full run after `io.import-archive` it timed out (Import opens a second document), alone it passes | PASS alone (`Results tabs=1`, `Model@3,Results@803`) |

## Own product defect (all `3d.del.*` order failures, `clip.cut-paste`, 2D twins)

Symptom: after some transactions the next mutating input is refused `input #N <verb> refused: dispatch-failed (user window=fem3d-model) — plugin.internal` and has no effect; nothing else is logged (no fatal, no panic text). Reproduced with `matrix-v3/mm-dc.mjs` (`S=` steps, `APP=2d|3d`), `mm-cut.mjs`:

| Steps (fresh session) | Result |
|---|---|
| solid delete, then support | second refused |
| solid delete, then combination | second refused |
| node `n2` delete (cascade: its support goes too), then support | second refused (3D and 2D) |
| copy, paste, then cut | cut refused |
| support, loadNodal, solid, then combination | combination refused |
| load (area) delete, then support | both pass |
| loadNodal, then combination | both pass |
| a 40 s wait between the steps | still refused |

So the poison follows a transaction of more than one mutation (solid = `RemoveLoad` + `DeleteSolid`, node = `DeleteSupport` + `DeleteNode`, paste = nodes plus elements); single-mutation transactions chain fine. After it a command from the Command panel also silently does nothing (addNode: counts unchanged, no log). 2D shows the same (`node2` then `support`, and `support`, `loadNodal`, then a tree selection of the region that no longer selects).

Where it is NOT: the command path. The new native law in `🎮️commands/🗂️remove-selection/🧪️tests/🔬️unit/🦀️.rs` (run by the `editor_app_2` target) removes a solid with its area load and then the support and then the combination on a built model, through the mounted app (`dispatch`): green on the current tree (see Verification). A twin on the bundled Demo was written but not run (the shared disk filled up, `no space on device`, during its compile) and was removed again rather than left unverified. So the 02:52 wasm differs from the current source. The matching peer fix: `guest-panic-shared-alias.md` (typed mount takes its owners only after the last fallible step, and `PendingLatestWinsCommand::close_step` closes the captured child frontier; `🔌️plugin/🎮️command/📥️admission/🦀️.rs` modified 11-29 04:11, after the wasm at 02:52), whose "never retires its frontier" second defect has exactly this symptom (a multi-mutation transaction leaves a captured frontier, the next typed mount is refused). That link is inferred, not proven here: the laws cannot go red on the old code any more.

Rows awaiting the next wasm: `3d.del.inspection-combination`, `-loadCase`, `-solid` (in the full-run order), `3d.clip.cut-paste` (in the full-run order), and the 2D twins `2d.del.inspection-region/-combination/-loadCase` (the failing step is the region tree selection after support and loadNodal deletes). If they still fail on the next wasm, the defect is a different one and `mm-dc.mjs`/`mm-cut.mjs` are the reproductions.

## 2D check

`2d.tree.analysis-row` PASS with the new check; `2d.del.inspection-node`, `-element`, `-support`, `-loadNodal` PASS alone. The 2D full-run failures of `del.inspection-*`, `io.*`, `clip.*` in `matrix-v3/2d/results.jsonl` were taken on the broken shell (all palette and Command panel rows failed there) and were not re-run in full here; the shell report lists the 2D shell rows green.

## Files changed

- `matrix-v3/checks-model.mjs`: `tree.analysis-row` (3D and 2D).
- `matrix-v3/checks-core.mjs`: `view.per-window-state` orbit drag away from geometry.
- `matrix-v3/lib.mjs`: `findRow` scrolls the virtualized tree in 600 px steps (40 steps) instead of five 3000 px jumps, which can skip over a section's rows.
- `🎮️commands/🗂️remove-selection/🧪️tests/🔬️unit/🦀️.rs` (3D): one new async law, `remove_selection_still_removes_after_a_solid_with_an_area_load_left_3d`.
- Kept probes: `matrix-v3/mm-dc.mjs` (delete sequence driver with console and alert capture), `mm-cut.mjs`, `mm-pws.mjs` (per-window state pixel diff), `mm-io.mjs`; runner `misc1129-law.sh`.
- A temporary `[DEBUG]` console line in `🔌️PluginRuntime/🖼️surface-refresh/🟦️.ts` was mine (vite returned 500 for about 3 minutes around 05:07 until it was fixed); it is removed and the file is identical to HEAD again.

## Verification

- Native: `misc1129-law.sh <filter>` = `cargo test -j 3 -p semio-s-artifact-fem-3d-editor --test editor_app_2` in `C:\t\m9` (`RUST_MIN_STACK=134217728`, no `CARGO_BUILD_BUILD_DIR`). Law `remove_selection_still_removes_after_a_solid_with_an_area_load_left_3d`: `1 passed; 0 failed` (4.4 s).
- Browser: before `del.inspection-support` "entities 40 -> 40"; after (fresh) "47 -> 46 (2473 ms)", `view.per-window-state` before "model e83d69cbf3->070d0a580e results ff3605c842->895674f6f9", after "results ff3605c842->ff3605c842", `tree.analysis-row` before "no Analysis row", after "treeRow=false summary=[Modal Count,Buckling Count,Deformation Scale] editable=0", `io.export` after "fem3d-20261129T054018Z.semio-archive 1295 bytes".

## Cleanup

`C:\t\m9` and `C:\t\m9tmp` removed; the private cargo dir was 1 KB, the build output went to the shared lane under `.cache`, and the last compile aborted with `no space on device` (C: 100 % used, 2.7 GB free; not caused by this ticket); no vite or 6086-6089 server touched; the ticket's `🗑️generated/misc1129` removed.
