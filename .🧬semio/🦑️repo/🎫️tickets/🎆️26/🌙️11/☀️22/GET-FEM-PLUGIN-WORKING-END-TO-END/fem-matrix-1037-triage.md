# 🔎 FEM Matrix 10:37 Triage

Read-only audit of the browser feature matrix run on the FEM wasm built 10:37 (chain start 10:45, log `🗑️generated/matrix-v3/all.log`).

## Source mapping

- The requested folder `🗑️generated/matrix-v3-1037/` does not exist. The 10:37-wasm chain wrote to `🗑️generated/matrix-v3/` (`all.log`: "chain start 10:45 (wasm 10:37)", 2d done 12:44, 3d done 14:31, viewers done 14:34, report wrote `feature-matrix-v3.md`).
- Per-app results: `🗑️generated/matrix-v3/{2d,3d,viewer2d,viewer3d}/results.jsonl` (+ `shots/`). Console `all-*.out` logs are in the same folder.
- `matrix-v3-0253/` and `matrix-v3-1952/` are older runs and were not used.
- Parsed with `🗑️generated/triage/tally.mjs`; non-pass rows in `🗑️generated/triage/fails.txt`.
- `3d-stale-harness.jsonl` in the matrix folder is a stale file and was not used.

## 1. Pass/fail counts per app

| App | Checks | PASS | FAIL | SKIP | Console fatal rows |
|---|---|---|---|---|---|
| 2D Editor | 176 | 124 | 52 | 0 | 1 (`2d.io.import-archive`) |
| 3D Editor | 203 | 169 | 30 | 4 | 1 (`3d.io.import-archive`) |
| 2D Viewer | 9 | 9 | 0 | 0 | 0 |
| 3D Viewer | 10 | 10 | 0 | 0 | 0 |
| **Total** | **398** | **312** | **82** | **4** | **2** |

Corrections to the brief: the `hist.redo-*` rows fail in 2D only. All `3d.hist.*` rows pass. Viewer 2D logs 3 console errors but all its rows pass.

SKIP rows (3D): `3d.sel.lasso` (no Lasso button), `3d.util.pan` (no Pan utility), `3d.cam.set-camera` (host gesture only), `3d.edit.element-section` (only 1 section option).

## 2. Failed rows

Format: id (row index in app results, duration) | first line of failure message | console fatal.

### 2D Editor (52)

- `2d.hist.redo-shift` (47, 48 s) | `Control+z -> nodes 12 (want 11, -1 ms)` | none
- `2d.hist.redo-y` (48, 48 s) | `Control+z -> nodes 13 (want 12, -1 ms)` | none
- `2d.hist.buttons` (49, 48 s) | `locator.click: Timeout 8000ms exceeded.` | none
- `2d.hist.palette-undo-redo` (51, 120 s) | `timeout after 120 s` | none
- `2d.del.inspection-element` (55, 38 s) | `locator.click: Timeout 6000ms exceeded.` | none
- `2d.del.inspection-loadNodal` (58) | `precondition: {"ok":false,...}` (summary shown, no row selected) | none
- `2d.del.inspection-region` (59) | `locator.click: Timeout 6000ms exceeded.` | none
- `2d.del.inspection-combination` (60) | `locator.click: Timeout 6000ms exceeded.` | none
- `2d.del.inspection-loadCase` (61) | `locator.click: Timeout 6000ms exceeded.` | none
- `2d.del.inspection-section` (62) | `precondition: {"ok":false,...}` | none
- `2d.del.inspection-material` (63) | `precondition: {"ok":false,...}` | none
- `2d.ckp.checkout` (69, 30 s) | `commit: true; Checkout row enabled after 29 ms; ... commands 45->45` | none
- `2d.focus.entity` (70, 65 s) | `select=true view changed after -1 ms` | none
- `2d.edit.material-name` (78) | `inspection field "Name" missing; inspection="ELEMENT | ID e5 | Kind | Bar ..."` | none
- `2d.edit.material-e` (79), `material-nu` (80), `material-rho` (81) | `inspection field ... missing` (same ELEMENT e5 text) | none
- `2d.edit.section-name` (82), `section-area` (83), `section-i` (84) | `inspection field ... missing` | none
- `2d.edit.support-node` (85) | `field Node missing` | none
- `2d.edit.support-tx` (86), `support-ty` (87), `support-rz` (88) | `field ... missing` | none
- `2d.edit.region-name` (89), `region-thickness` (90), `region-mesh` (91) | `inspection field ... missing` | none
- `2d.edit.load-nodal-value` (93) | `inspection field "Value" missing` (ELEMENT text, Material C24 Timber) | none
- `2d.edit.load-area-pressure` (94) | `inspection field "Pressure" missing` | none
- `2d.edit.load-member-value` (95, 55 s) | `locator.click: Timeout 8000ms exceeded.` | none
- `2d.edit.loadcase-name` (96), `loadcase-selfweight` (97) | `inspection field ... missing` | none
- `2d.edit.combination-name` (98), `combination-term` (99) | `inspection field ... missing` | none
- `2d.edit.combination-add-term` (100) | `no Add Term control` | none
- `2d.act.addRegion` (124, 52 s) | `locator.click: Timeout 8000ms exceeded.` | none
- `2d.act.setSelfWeight` (128, 110 s) | `case chs76 tag false -> false (wanted true); no effect before timeout; via command` | none
- `2d.act.clearSelection` (130, 55 s) | `via palette; ... cleared after -1 ms selection={"id":"chs76",...}` | none
- `2d.act.selectAll` (131, 56 s) | `via palette; ... elements=11; selected after -1 ms` (SUMMARY shown) | none
- `2d.act.setSelectionMode` (132, 94 s) | `single: ... picks true/true -> 2 SELECTED` | none
- `2d.act.setResultDisplay` (137, 101 s) | `modelPaletteHasIt=0; no effect before timeout; via palette` | none
- `2d.act.setActiveExample` (138, 1360 s over 3 tries) | `Demo: effect after 8028 ms; via command; ... counts null -> null` | none
- `2d.res.source-live` (139, 65 s) | `shows "Dead Load" imageChanged after 146 ms caption "" -> ""` | none
- `2d.res.source-uls` (141) | `shows "Dead Load" imageChanged after 137 ms caption "" -> ""` | none
- `2d.res.mode-modal` (142) | `shows "Static" imageChanged after 129 ms caption "" -> ""` | none
- `2d.res.mode-buckling` (143) | `shows "Static" imageChanged after 124 ms caption "" -> ""` | none
- `2d.res.mode-index` (145, 247 s) | `caption "" -> "" imageChanged after -1 ms` | none
- `2d.res.deformation-scale` (146) | `imageChanged after -1 ms, document value null` | none
- `2d.res.modal-count` (147, 237 s) | `value=4 document value landed after -1 ms solved after -1 ms` | none
- `2d.res.buckling-count` (148, 237 s) | `value=2 document value landed after -1 ms solved after -1 ms` | none
- `2d.res.space-toggle` (152, 31 s) | `started=false stopped=true distinct=8 frozenAfterSecondSpace=false` | none
- `2d.io.import-archive` (161, 29 s) | `counts ... edit: "X" "6.5" -> "6.25" (wa...` | `[actor] original-turn.semantic plugin.internal.zero-progress: runtime close cleanup faulted for instance 1 ... (elapsed 446500us, ceiling 8000us)`

### 3D Editor (30)

- `3d.shell.command-locale` (13, 45 s) | `input box=null` | none
- `3d.ckp.checkout` (71, 32 s) | `commit: true; Checkout row enabled after 11 ms; ... commands 45->45` | none
- `3d.act.addBar` (136, 38 s) | `locator.click: Timeout 8000ms exceeded.` | none
- `3d.act.addFrame` (137, 38 s) | `locator.click: Timeout 8000ms exceeded.` | none
- `3d.act.addNodalLoad` (141, 86 s) | `no effect before timeout; via command; args=[caseId,value,dof,nodeId]; execute 75627 ms` | none
- `3d.act.addMemberUdl` (142, 80 s) | `no effect before timeout; via command; args=[caseId,wz,wy,wx,elementId]` | none
- `3d.act.addAreaLoad` (143, 82 s) | `no effect before timeout; via command; args=[caseId,pressure,solidId]` | none
- `3d.act.addSolid` (144, 38 s) | `locator.click: Timeout 8000ms exceeded.` | none
- `3d.act.unknown-reference-refusals` (146, 74 s) | `locator.click: Timeout 8000ms exceeded.` | none
- `3d.act.setSelfWeight` (149, 78 s) | `case | tag false -> false (wanted true); no effect before timeout; via command` | none
- `3d.act.selectAll` (152, 26 s) | `via palette; ... selected after 432 ms 16 SELECTED` (elements=undefined) | none
- `3d.act.setSelectionMode` (153, 144 s) | `single: ... picks true/false -> ELEMENT` | none
- `3d.act.setResultDisplay` (158, 73 s) | `modelPaletteHasIt=0; no effect before timeout; via palette` | none
- `3d.act.setActiveExample` (159, 581 s) | `House: no effect before timeout; via command; execute 439820 ms` | none
- `3d.res.source-live` (160, 61 s) | `shows "Dead Load" imageChanged after 144 ms caption "Case: dead" -> "Case: dead"` | none
- `3d.res.source-dead` (161, 90 s) | `shows "Dead Load" imageChanged after -1 ms` | none
- `3d.res.source-uls` (162, 110 s) | `shows "Dead Load" imageChanged after -1 ms` | none
- `3d.res.mode-modal` (163, 111 s) | `shows "Static" imageChanged after -1 ms` | none
- `3d.res.mode-buckling` (164, 113 s) | `shows "Static" imageChanged after -1 ms` | none
- `3d.res.mode-static` (165, 94 s) | `shows "Static" imageChanged after -1 ms` | none
- `3d.res.mode-index` (166, 281 s) | `caption "Case: dead" -> "Case: dead" imageChanged after -1 ms` | console error x1
- `3d.res.deformation-scale` (167, 46 s) | `imageChanged after -1 ms, document value null` | none
- `3d.res.modal-count` (168, 34 s) | `value=4 document value landed after -1 ms solved after 8 ms` | none
- `3d.res.buckling-count` (169, 33 s) | `value=2 document value landed after -1 ms solved after 6 ms` | none
- `3d.res.error-caption` (181, 176 s) | `refusedKept=true; ... solved again after -1 ms "Case: dead · Analysis queued"; valid edit true; re-solved 615 ms` | none
- `3d.io.import-archive` (185, 62 s) | `counts null -> null; edit: "X" "6" -> "6.25" (wanted "6.25") in 2651 ms` | `[actor] original-turn.semantic plugin.internal.zero-progress: runtime close cleanup faulted for instance 1 ... (elapsed 438100us, ceiling 8000us)`
- `3d.example.demo` (198, 83 s) | `combobox="Demo" ... counts null -> null solved=2 ms` | none
- `3d.example.concrete-forest` (199, 49 s) | `combobox="Concrete Forest" ... counts null -> null` | none
- `3d.example.house` (200, 49 s) | `combobox="Concrete Forest" ... counts null -> null` | none
- `3d.example.no-example-then-demo` (201, 300 s) | `Demo=null cleared=false in -1 ms (null) restored=false` | none

## 3. Root-cause clusters

Earliest row = lowest index in that app's results. Source hints are from grep in `C:\semio\✏️s\🔌️plugins\🏗️fem` (Rust guest paths, abbreviated `…/✏️editor/` = `🗿️artifacts/◻️2d` or `🧊️3d` under `🏅️standards/🔖️1/🪆️subsets/🌐️any/`). The TS shell grep under `C:\semio\✏️s\🧑‍💻dev` returned no specific hits for these ids.

| # | Cluster | Rows (2D / 3D) | Earliest failing row | Evidence (first line) | Likely source | Type |
|---|---|---|---|---|---|---|
| C1 | History redo keys/buttons and palette undo-redo (2D only) | 4 (4 / 0) | `2d.hist.redo-shift` (47) | `Control+z -> nodes 12 (want 11)`; click timeout; `timeout after 120 s`. All `3d.hist.*` pass | 2D history undo/redo in `…/✏️editor/🧪️tests/🕰️history-undo-and-alternatives/`, `…/🧪️tests/🔁️results-settle/`; TS History panel. Known, being fixed | product, 2D |
| C2 | Inspection Delete on 2D entities; failed delete leaves stale selection | 7 (7 / 0) | `2d.del.inspection-element` (55) | Delete `locator.click` timeout 6000 ms, then `precondition` (SUMMARY, no row selected) for loadNodal, section, material. 3D del rows pass | Harness: `matrix-v3/checks-core.mjs:530-538` uses `btn("Delete").last()` with a 6 s click. Also 2D inspector Delete in TS shell. Not yet split between selector and product | harness or 2D shell (unverified) |
| C3 | 2D property edits: inspection field not found, wrong entity selected | 22 (22 / 0) | `2d.edit.material-name` (78) | `inspection field "Name" missing; inspection="ELEMENT | ID e5 | Kind | Bar ..."` while the target was a Material row. Load rows show `C24 Timber`. `combination-add-term`: `no Add Term control` | Harness `matrix-v3/lib.mjs:222` (`selectRow`) and `:425` (`editField`), then cascade from C2 (stale selection). Possible 2D tree-selection product bug | cascade from C2, harness first |
| C4a | Palette button click timeouts (Add Region/Bar/Frame/Solid, refusal check) | 5 (1 / 4) | `2d.act.addRegion` (124) | `locator.click: Timeout 8000ms exceeded.` after ~38-52 s per row | Palette button locator in `matrix-v3/lib.mjs` (~`:472-538`) and palette rendering in the TS shell | unclear: harness locator or palette UI |
| C4b | Command or palette action with arguments: no effect, 60-110 s execute | 7 (2 / 5) | `2d.act.setSelfWeight` (128) | `via command; args=[enabled,caseId]; execute 71983 ms; no effect`. Same for `addNodalLoad`, `addMemberUdl`, `addAreaLoad`, `setResultDisplay` | Command-bar argument submission; Rust guest `…/✏️editor/🎮️commands/📍️add-nodal-load/` and `…/🎛️play-app-editor/`. Console errors 0 | product or harness (execute path) |
| C4c | Selection and focus actions (select all, select mode, clear selection, focus recentre) | 6 (4 / 2) | `2d.focus.entity` (70) | `select=true view changed after -1 ms`; `cleared after -1 ms selection={"id":"chs76"}`; `selected after -1 ms SUMMARY`; 3D: `elements=undefined`, `picks true/false` | Selection commands in `…/✏️editor/🎛️play-app-editor/`; 3D count readback in harness | mixed; 3D part looks like harness readback |
| C5 | Results controls do not change the image or caption (Source, Mode, Scale, Counts, playback) | 19 (9 / 10) | `2d.res.source-live` (139) | `shows "Dead Load" imageChanged ... caption "" -> ""`; `document value null`; `value=4 document value landed after -1 ms`; `space-toggle: started=false` | Results window: `…/🧊️3d/…/✏️edit/🪟️windows/📊️results/` (3D) and `…/◻️2d/…/🧪️tests/🔁️results-settle/`. Starts right after C4b `setResultDisplay` (137), likely cascade | product, probably downstream of C4b |
| C6 | Refused invalid edit leaves caption stuck on "Analysis queued" | 1 (0 / 1) | `3d.res.error-caption` (181) | `refusedKept=true ... solved again ... "Case: dead · Analysis queued"` (176 s); valid edit re-solves in 615 ms | 3D `…/✏️editor/🧵️session/🧪️tests/🪪️render-revision/` and `…/📋️manifest/`; `…/🗣️terminology/` contains "Analysis queued". Likely product: refused edit queues analysis without a solve | product |
| C7 | House example stall (~440 s) with zero-progress cleanup fault; example switching does not land | 8 (2 / 6) | `2d.act.setActiveExample` (138) | 3D: `House: no effect before timeout; execute 439820 ms`; `combobox="Concrete Forest"` after House; `Demo=null cleared=false` (300 s). Fatal in both `io.import-archive` rows: `plugin.internal.zero-progress ... elapsed 446500us / 438100us, ceiling 8000us` | Rust guest `…/🎮️commands/📚️set-active-example/`, `…/⚙️engine/🖥️app-surface/🦀️.rs`; cleanup pump in `…/🧪️tests/🔁️live-cleanup/` (2D and 3D). Note: the zero-progress `elapsed` is 438 ms (us units), not 440 s; the 440 s is the House execute time | product |
| C8 | Palette History "Checkout Checkpoint" executes but state does not change | 2 (1 / 1) | `2d.ckp.checkout` (69) | `Checkout row enabled after 29 ms; execute 1506 ms; commands 45->45`. Same on 3D | History checkout in `…/🕰️history-undo-and-alternatives/` (2D and 3D). Identical in both apps, so likely product | product |
| C9 | 3D command-bar locale input never renders | 1 (0 / 1) | `3d.shell.command-locale` (13) | `input box=null` after 4 s wait | Harness probe `checks-core.mjs:85-92` (`[id="<row>.arg.locale.input"]`) or Command panel TS shell. Unverified | unclear |

Fatal consoles: only C7 (`io.import-archive`, both apps, `plugin.internal.zero-progress`). Console error x1 is on `3d.res.mode-index` (C5), x2 on viewer2d `wheel-zoom`, all passing.

## Cascade notes

- C1 (2D hist) runs at rows 47 to 51, before C2 at 55. C2 precedes C3 at 78. The 2D redo failure appears to leave the editor in a state that breaks later Delete and edit rows. 3D has no hist failures and no delete or edit failures, which suggests the cascade is 2D-specific.
- C4b `setResultDisplay` (2D row 137, 3D row 158) comes directly before the C5 results rows (2D 139 onward, 3D 160 onward). Results controls probably fail because their setup action never applied.
- C2 and C3 are 2D only. 3D equivalents pass, so the Delete/selection path in 2D is the first place to look, but a harness selector mismatch is not yet ruled out.

## Open items

- Confirm C2 and C3 by replaying a single 2D delete with `await page.locator(...).last()` and comparing against `.filter({visible:true})`. Not done (read-only).
- C5 and C7 need a manual run of `setResultDisplay` and `setActiveExample` outside the harness to decide product vs harness.
- Verify the House stall in the 3D host by timing `set-active-example` directly. The 440 s run is in `3d/results.jsonl` line for `3d.act.setActiveExample`.
