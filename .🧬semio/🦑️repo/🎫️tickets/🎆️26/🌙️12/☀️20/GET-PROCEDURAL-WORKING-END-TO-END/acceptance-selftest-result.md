# Acceptance run

Site `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/🗑️generated/site-trial-next`, build `b5e7ab5c24a384c1`. 22 pass, 52 fail, 7 not testable. Screenshots: `🗑️generated/acceptance/<check>.<profile>.png`; console errors in full: `acceptance-result.json`.

## Measurements

| editor.profile | what | value |
|---|---|---|
| 2d.desk-dark-en | cold start to finished preview | not finished (the evaluation did not finish with geometry) |
| 2d.desk-dark-en | warm start to finished preview | not finished (the evaluation did not finish with geometry) |
| 2d.desk-dark-en | preview pan | p50 17 ms, p95 17 ms, max 17 ms, 118 frames |
| 2d.desk-dark-en | preview zoom | p50 17 ms, p95 17 ms, max 17 ms, 90 frames |
| 2d.desk-dark-en | graph pan | p50 17 ms, p95 17 ms, max 17 ms, 89 frames |
| 2d.desk-dark-en | graph zoom | p50 17 ms, p95 17 ms, max 17 ms, 60 frames |
| 2d.desk-dark-en | idle CPU over 10 s | 0 % of one core |
| 3d.desk-dark-en | cold start to finished preview | not finished (the evaluation did not finish with geometry) |
| 3d.desk-dark-en | warm start to finished preview | not finished (the evaluation did not finish with geometry) |
| 3d.desk-dark-en | preview pan | p50 17 ms, p95 17 ms, max 17 ms, 41 frames |
| 3d.desk-dark-en | preview zoom | p50 17 ms, p95 17 ms, max 17 ms, 82 frames |
| 3d.desk-dark-en | graph pan/zoom | not measured (locator.boundingBox: Timeout 15000ms exceeded.
Call log:
  -) |
| 3d.desk-dark-en | idle CPU over 10 s | 0 % of one core |

## Checks

| check | what | desk-dark-en | notes |
|---|---|---|---|
| 2d.1 | first load shows progress, then the editor with a drawing | fail | desk-dark-en: the evaluation did not finish with geometry [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.2 | language changes in the editor and stays after a reload | pass | desk-dark-en: switched to de and kept [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.3 | reload keeps the editor without downloading a core again | fail | desk-dark-en: the preview reports no geometry [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.4 | example picker | fail | desk-dark-en: the evaluation did not finish with geometry [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.5 | add a node by keyboard search | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.6 | add a node from the catalogue | fail | desk-dark-en: neither drag nor double-click adds the node [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.7 | wire two ports | pass | desk-dark-en: disconnected in the form and restored (pointer drag between ports not driven: ports have no DOM position) [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.8 | slider by pointer or key changes the value and the drawing | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.9 | undo reverts the last edit | pass | desk-dark-en: added node removed (no slider to drive) [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.10 | redo applies it again | pass | desk-dark-en: node removed and back [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.11 | delete a node with its wires, undo restores | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.12 | copy and paste a node | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.13 | duplicate and tidy | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.14 | select by rectangle and Mod+A | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.15 | pick a shape in the preview | fail | desk-dark-en: a click on the drawing selects and marks nothing [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.16 | pan the preview | pass | desk-dark-en: p50 17 ms, p95 17 ms, max 33 ms, 119 frames [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.17 | zoom the preview | pass | desk-dark-en: zoomed [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.18 | fit the drawing | fail | desk-dark-en: Shift+1 does not bring the drawing back [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.19 | show mode | fail | desk-dark-en: choosing another show mode changes nothing in the preview [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.20 | export SVG | fail | desk-dark-en: no file was downloaded; the editor says: The graph cannot be shown. [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.21 | export PDF and PNG | fail | desk-dark-en: the format list offers none of /PDF/PNG/i (only SVG Drawing) [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.22 | export DXF and DWG | fail | desk-dark-en: the format list offers none of /DXF/DWG/i (only SVG Drawing) [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.23 | export JSON and TXT | fail | desk-dark-en: the format list offers none of /JSON/Text/TXT/i (only SVG Drawing) [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.24 | import a drawing file | fail | desk-dark-en: the import adds no source node [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.25 | export the document and import it again | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.26 | a changed value survives a reload | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.27 | new, open and rename a document | not testable | desk-dark-en: no list of browser documents is reachable from this editor [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.28 | a bad import says so and keeps the document | pass | desk-dark-en: message: “broken.svg” is not a document archive.Close [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.29 | dark and light by command and by the system | pass | desk-dark-en: both schemes, header follows [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.30 | fits the window | pass | desk-dark-en: graph 792x770, preview 648x770 [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.L1 | 06: the node problem list stays clear of the Utilities chip | not testable | desk-dark-en: no node problem list appeared [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.L2 | 06: the graph failure notice sits at the top, clear and reachable | fail | desk-dark-en: the notice is in the lower half [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.L3 | 06: the compute badge stays clear of Window Options | not testable | desk-dark-en: the 2D preview has no compute badge |
| 2d.L4 | 06: tool run buttons wrap inside the panel, which does not open by itself | not testable | desk-dark-en: no run with actions is listed [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 2d.L5 | a running evaluation is visible without the panel | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [1 console errors: [flow] session unavailable on window:generation2d-main Error: Flow Wasm source is required] |
| 3d.1 | first load shows progress, then the editor with a drawing | fail | desk-dark-en: the evaluation did not finish with geometry [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.2 | language changes in the editor and stays after a reload | pass | desk-dark-en: switched to de and kept [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.3 | reload keeps the editor without downloading a core again | fail | desk-dark-en: the preview reports no geometry [2 console errors: undeclared refusal interactive-job.worker-continuation: OwnershipLimit: original latch backing must be admitted before mutation []] |
| 3d.4 | switch the example | fail | desk-dark-en: the evaluation did not finish with geometry [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.5 | add a node by keyboard search | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.6 | add a node from the catalogue | fail | desk-dark-en: neither drag nor double-click adds the node [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.7 | wire two ports | fail | desk-dark-en: disconnect removes no wire [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.8 | slider by pointer or key changes the value and the drawing | fail | desk-dark-en: Enter on a node in the outline selects nothing [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.9 | undo reverts the last edit | fail | desk-dark-en: Add Widget adds no node [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.10 | redo applies it again | fail | desk-dark-en: locator.click: Timeout 15000ms exceeded. [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.11 | delete a node with its wires, undo restores | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.12 | copy and paste a node | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.13 | select in the viewport | fail | desk-dark-en: locator.boundingBox: Timeout 15000ms exceeded. [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.14 | orbit | pass | desk-dark-en: turned [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.15 | pan and zoom the view | fail | desk-dark-en: locator.boundingBox: Timeout 15000ms exceeded. [8 console errors: undeclared refusal interactive-job.worker-continuation: OwnershipLimit: original latch backing must be admitted before mutation []] |
| 3d.16 | fit view | fail | desk-dark-en: locator.boundingBox: Timeout 15000ms exceeded. [8 console errors: undeclared refusal interactive-job.worker-continuation: OwnershipLimit: original latch backing must be admitted before mutation []] |
| 3d.17 | show mode cycles | fail | desk-dark-en: locator.boundingBox: Timeout 15000ms exceeded. [7 console errors: undeclared refusal interactive-job.worker-continuation: OwnershipLimit: original latch backing must be admitted before mutation []] |
| 3d.18 | sun and level of detail | pass | desk-dark-en: sun toggled [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.19 | export STL | fail | desk-dark-en: no file was downloaded; the editor says: The graph cannot be shown. [6 console errors: undeclared refusal interactive-job.worker-continuation: OwnershipLimit: original latch backing must be admitted before mutation []] |
| 3d.20 | export OBJ, PLY, glTF, GLB | fail | desk-dark-en: no file was downloaded; the editor says: The graph cannot be shown. [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.21 | export LAS, DWG, PNG, DXF | fail | desk-dark-en: no file was downloaded; the editor says: The graph cannot be shown. [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.22 | export STEP, JSON, TXT | fail | desk-dark-en: no file was downloaded; the editor says: The graph cannot be shown. [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.23 | 3MF export | fail | desk-dark-en: the format list offers none of /3MF/i (only STL Mesh, OBJ Mesh, PLY Mesh, glTF Mesh, LAS Point Cloud, DWG Drawing, Semio Text (whole artifact)) [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.24 | import a mesh file | fail | desk-dark-en: the import adds no source node [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.25 | export the document and import it again | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.26 | a changed value survives a reload | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.27 | new, open and rename a document | not testable | desk-dark-en: no list of browser documents is reachable from this editor [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.28 | a bad import says so and keeps the document | pass | desk-dark-en: message: The graph cannot be shown.
Nodes could not be computed because an extension failed to load or run (flow-extension-math)
 [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.29 | dark and light by command and by the system | pass | desk-dark-en: both schemes, header follows [8 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.30 | fits the window | pass | desk-dark-en: graph 979x770, preview 461x602 [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.L1 | 06: the node problem list stays clear of the Utilities chip | not testable | desk-dark-en: no node problem list appeared [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.L2 | 06: the graph failure notice sits at the top, clear and reachable | fail | desk-dark-en: the notice is in the lower half [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.L3 | 06: the compute badge stays clear of Window Options | pass | desk-dark-en: clear [8 console errors: undeclared refusal interactive-job.worker-continuation: OwnershipLimit: original latch backing must be admitted before mutation []] |
| 3d.L4 | 06: tool run buttons wrap inside the panel, which does not open by itself | fail | desk-dark-en: the tool runs panel opened by itself [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
| 3d.L5 | a running evaluation is visible without the panel | fail | desk-dark-en: the graph cannot be shown, so nothing can be selected [2 console errors: [flow] session unavailable on window:procedural-main Error: Flow Wasm source is required] |
