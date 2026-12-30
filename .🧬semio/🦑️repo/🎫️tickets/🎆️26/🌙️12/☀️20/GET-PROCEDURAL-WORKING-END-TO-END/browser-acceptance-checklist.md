# ✅️ Browser acceptance checklist (read from source, 2026-12-24)

**Scope and method:** read-only. Nothing was run, compiled or opened in a browser, so every expected result below is inferred from source unless marked otherwise. Labels are the English strings in the source; where I could not find a label I say so instead of guessing.

**Path legend (every path below is absolute; the short names expand as follows):**
- `REPO` = `/Users/ueli/Documents/semio`
- `PROC` = `REPO/✏️s/🔌️plugins/🌀️procedural`
- `G2D` = `PROC/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `G3M` = `PROC/🗿️artifacts/🧊️generation3d/🦀️.rs` (3D manifest, the file that declares labels, keys and args)
- `G3D` = `PROC/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `EL` = `REPO/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`
- `NG` = `EL/🕸️NodeGraph`
- `FW` = `REPO/🧰️framework/🛍️products/💻️os/🔨️modules`
- `SITE` = `REPO/🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site`
- `TICK` = `REPO/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END`
- `PROBE` = `REPO/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END`

## 2D editor (Procedural 2D, `#/generation2d`)

| # | User action | Exact UI way (English label) | Expected visible result | Handler (file:line) |
|---|---|---|---|---|
| 1 | First load, or direct link | Start page link "Procedural 2D" (de "Prozedural 2D"), or type `#/generation2d` | Progress "x of y MB", then editor with the Demo drawing in the preview | `SITE/⚛️site.tsx:9-16` (route), `:20-50` (download), `:123` (link); `SITE/🔣️.json` firstLoad = procedural, flow-extension-draw |
| 2 | Language switch | Start page buttons "English" / "Deutsch" | Titles and labels change; choice kept after reload. **MISSING in the editor route**: no language control there | `SITE/⚛️site.tsx:67-69`, `:71-79` (buttons); `:83-106` (editor branch, no buttons); `SITE/🟦️.tsx:14` (stored locale) |
| 3 | Reload editor | Browser reload at the same `#/generation2d` | Same editor; no core re-download | `SITE/🛰️worker/🟨️.js` (service worker cache); probe `PROBE` steps: `TICK/procedural-site-browser-check.md` step 4 |
| 4 | Example switching | Navbar example picker (combobox; accessible name not in source), option "Demo" | Picker shows Demo; drawing redrawn. Only one example exists | `G2D/✏️editor/🦀️.rs:196` ("Set Active Example"), `:308` (arg); `G2D/✏️editor/🎮️commands/🎨️set-active-example/🦀️.rs`; `G2D/📚️examples/🎬️demo` |
| 5 | Add node by search | Click canvas, press `/` or `f` or `F`, type, Enter | Spotlight opens; chosen operator added as node. Result list not verified | `NG/⌨️keymap/🟦️.ts:59` (search intent); `NG/⌨️flow-keys/🟦️.ts:114-117`; `NG/🪄️catalogue-spotlight/🟦️.tsx:106,154` |
| 6 | Add node from catalogue | Catalogue panel tab (tab label **not located** in source), drag item to canvas or double-click | Node appears at drop point. The catalogue has no search field (gap 25) | `G2D/✏️editor/🦀️.rs:180` (panel); `G2D/📌️panels/🛍️catalogue/🦀️.rs:118-134`; `NG/🟦️.tsx:683` (drag); command "Add Widget" `G2D/✏️editor/🦀️.rs:184`, handler `G2D/✏️editor/🎮️commands/🧩️add-widget/🦀️.rs` |
| 7 | Wire two ports | Drag from output port to input port; command "Connect Ports" (4 args) | Wire drawn; mismatched type refused | `NG/🔌️keyboard-connection` (keyboard form); `G2D/✏️editor/🦀️.rs:187`; `G2D/✏️editor/🎮️commands/🔌️connect-media-ports/🦀️.rs` |
| 8 | Slider drag with live preview; keyboard nudge | Drag slider on node (name "Width" in Demo, per probe), or focus it and press ArrowRight | Value moves; preview repaints. Per-step live repaint not verified | `NG/🎛️operator-inputs/🟦️.ts:67-68`; `PROBE`-style probe `G2D` file `g2d-edit-history-probe.ts:59,125` (in `PROBE`) |
| 9 | Undo | Mod+Z (Cmd+Z on Mac), or button "Undo" | Last edit reverted | `G2D/✏️editor/🦀️.rs:334` (`mod+z`); `FW/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs:46-47` ("Undo"); probe `g2d-edit-history-probe.ts:131` |
| 10 | Redo | Mod+Shift+Z, Mod+Y, or button "Redo" | Edit re-applied | `G2D/✏️editor/🦀️.rs:335`; `FW/…/⏪️history-and-host-event-actions/🦀️.rs:50-52` ("Redo"); probe `g2d-edit-history-probe.ts:135` |
| 11 | Delete node or wire | Select, press Delete or Backspace; or "Remove Widget" in context menu | Node and wires removed; Undo restores | `NG/⌨️keymap/🟦️.ts:57`; `NG/⌨️flow-keys/🟦️.ts:68` (remove), `:155` (delete case); `G2D/✏️editor/🦀️.rs:185` ("Remove Widget") |
| 12 | Copy, cut, paste nodes | Mod+C, Mod+X, Mod+V; Paste asks "Anchoring" (Original, Middle, Centroid, corners) | Copies appear at anchor. Large paste (over 160 KiB) has no progress; duplicate wire refused silently | `FW/…/⏪️history-and-host-event-actions/🦀️.rs:178-188`; `TICK/generation2d-production-gaps.md` row 26; graph authoring `PROC/🫀️foundation/🕸️graph-authoring/🦀️.rs:556-558` |
| 13 | Duplicate, group, ungroup, tidy, rename | Mod+D, Mod+G, Mod+Shift+G, Shift+L, F2 (rename: clusters only) | Node copied / grouped / ungrouped / tidied / rename field opened | `NG/⌨️keymap/🟦️.ts` (modified-key branch, about :43-50, not line-checked), `:56` (tidy), `:55` (F2); `NG/⌨️flow-keys/🟦️.ts:94` (run switch) |
| 14 | Select nodes | Click node; rectangle drag on graph; Mod+A | Nodes highlighted in graph only | interaction "graph" (Pick, Rectangle) in `G2D/✏️editor/🦀️.rs` (block about :316-330, not line-checked); `NG/⌨️flow-keys/🟦️.ts:94` (selectAll) |
| 15 | Pick a shape in the preview | Click a drawn shape | **MISSING**: no pick record, no hover or selection sync | `TICK/generation2d-production-gaps.md` row 5; `EL/📐️Canvas2dHost/🎯️local-select/🟦️.ts:52-55` (no `meta.pick`); `G2D/✏️editor/🎮️commands/⬇️canvas-pointer-down` (empty) |
| 16 | Pan preview | Two-finger scroll, Shift+wheel, or hold Space and drag | Canvas moves | `EL/📐️Canvas2dHost/🧭️navigation/🟦️.ts:22` (wheel classes), `:34-35` (Space); `G2D/✏️editor/🎮️commands/🛞️canvas-wheel` |
| 17 | Zoom | Wheel notch or pinch in preview; `+` / `-` on graph | Zoom around pointer (preview) or centre (graph) | `EL/📐️Canvas2dHost/🧭️navigation/🟦️.ts:22`; `NG/⌨️keymap/🟦️.ts:52-53` |
| 18 | Fit | Preview: Shift+1 (all), Shift+2 (selection). Graph: `0` (all), Shift+0 (selection). **No toolbar Fit button (MISSING)**; first drawing is not auto-framed | Drawing framed in view | `EL/📐️Canvas2dHost/🧭️navigation/🟦️.ts:77-78`, `:84`; `NG/⌨️keymap/🟦️.ts:51`, `:54`; `TICK` row 6 (`framing: None` at `G2D/…/👁️preview/🦀️.rs:75`) |
| 19 | Show mode | Context menu or palette "Set Show Mode"; values Preview / Wireframe / Generate. No shortcut | Preview layout changes; Generate switches editor mode | `G2D/✏️editor/🦀️.rs:195` ("Set Show Mode"), `:303-305` (options); `G2D/✏️editor/🎮️commands/👁️set-show-mode/🦀️.rs` |
| 20 | Export SVG | Mod+Shift+E, or "Export Drawing" (context menu); format "SVG Drawing" is default | Download `drawing.svg` (image/svg+xml) | `G2D/✏️editor/🦀️.rs:208` ("Export Drawing"), `:211-214` (arg, key); `G2D/✏️editor/📤️svg-file/🦀️.rs:25` (default), `:73`; `G2D/✏️editor/🎮️dispatch/🦀️.rs:100`; probe `g2d-edit-history-probe.ts:106-117`. Refuses if no preview window is open (gap 9) |
| 21 | Export PDF, PNG | "PDF Document" → `drawing.pdf`; "PNG Image" → `drawing.png` (one pixel per unit) | Download | formats `G2D/🚪️io/📤️export/🗂️formats/🦀️.rs:13`; `G2D/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs:10`; `…/📷️png/🔖️1.2/✳️any/🦀️.rs:11` |
| 22 | Export DXF, DWG | "DXF Drawing" → `drawing.dxf`; "DWG Drawing" → `drawing.dwg` | Download; not opened in CAD (not run) | formats `…/🗂️formats/🦀️.rs:13`; `…/📐️dxf/🔖️r12/✳️any/🦀️.rs:12`; `…/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs:12` |
| 23 | Export JSON, TXT | "JSON Document" → `generator.json`; "Text Document" → `generator.txt` | Download of the generator document | formats `…/🗂️formats/🦀️.rs:13`; `…/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:13`; `…/🔤️txt/🔖️utf-8/✳️any/🦀️.rs:7` |
| 24 | Import SVG, DXF, DWG, PDF | "Import File…" (context menu; no shortcut). Picker accepts `.svg,.dxf,.dwg,.pdf,.json,.txt` | Drawing added as a new source, **not wired to an output**, so not exported (gap 9). DWG and PDF text only (gap 20) | `G2D/✏️editor/🦀️.rs:215-217` ("Import File…"); `G2D/✏️editor/🎮️commands/📂️import-drawing-request/🦀️.rs:15` (accept list); `G2D/✏️editor/📥️drawing-import/🦀️.rs`; `G2D/🚪️io/📥️import/🖊️drawing/🦀️.rs:24-26` (96 KiB limit) |
| 25 | Import JSON or TXT document | Same "Import File…" picker, choose `.json` or `.txt` | Generator replaced by the document | `G2D/✏️editor/🦀️.rs:217` (description: JSON or text replaces the generator); same accept filter |
| 26 | Save and reload persistence | Move a slider, then reload the page | Value still there. Site text: "Your work stays in this browser." Save call not located; treat as found, not verified | `SITE/🔣️.json` labels (en `lead`); `FW/🛍️…/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🟦️.ts:78-89` (labels) |
| 27 | New, open, rename document | Labels in the browser documents list: "New document", "Open", "Rename". No New/Open/Rename **command** in the 2D manifest (**MISSING as command**) | List and labels exist; mount point in the 2D editor not located | `…/🏛️ShellHost/🗃️browser-documents/🟦️.ts:81` ("New document"), `:83` ("Open"), `:85` ("Rename"), `:89` ("Delete") |
| 28 | Error display on bad input | Import a corrupt or unsupported file | Transient notice; per-node errors on the graph; red error lines drawn on canvas at world (8,16) (gap 16). Exact text for a corrupt SVG **not located** | `…/🏛️ShellHost/🍞️transient-notice/`; `G2D/🚪️io/📥️import/`; error overlay `TICK` row 16 (`PRE :64-87,135-150`) |
| 29 | Dark mode | Follow OS setting (no toggle found) | Shell sets `data-color-scheme` to dark or light. **Visible toggle MISSING** (action `SET_UI_APPEARANCE` exists, no menu label located) | `…/🏛️ShellHost/🎛️platform-prefs/🟦️.ts:13` (`prefers-color-scheme`), `:53`; `…/🏛️ShellHost/🎯️shell-actions/🟦️.ts:77` |
| 30 | Mobile width 375 × 812 | Resize to mobile, load start page and editor | Start page: one column (`sm:` breakpoint) and no horizontal overflow. Editor: **no mobile layout handler found (MISSING)**; check by eye | `SITE/⚛️site.tsx:123` (`sm:grid-cols-2`); `SITE/🌐️.html:16` (`overflow-hidden`); probe `PROBE` file `procedural-site-probe.js` (`overflowX`) |

## 3D editor (Procedural 3D, `#/generation3d`)

| # | User action | Exact UI way (English label) | Expected visible result | Handler (file:line) |
|---|---|---|---|---|
| 1 | First load, or direct link | Start page link "Procedural 3D" (de "Prozedural 3D"), or `#/generation3d` | Progress, then editor with a preview drawn. `flow` core not requested at boot | `SITE/⚛️site.tsx:20-50`, `:123`; `SITE/🔣️.json` firstLoad = procedural, flow-extension-brep, flow-extension-math; `TICK/procedural-site-browser-check.md` step 5 |
| 2 | Language switch | Start page "English" / "Deutsch" only | Labels change. **Editor-route language switch MISSING** | `SITE/⚛️site.tsx:67-79`, `:83-106` (no buttons in editor branch) |
| 3 | Reload editor | Browser reload | Same editor; no core re-download | `SITE/🛰️worker/🟨️.js`; `TICK/procedural-site-browser-check.md` step 4 |
| 4 | Example switching | "Set Active Example"; options: Hexagonal Mushroom Column, Mesh Workbench, Rectangle Extrude Volume, Sphere Cut With Torus, Box Fillet Preview, Sphere Box Fuse, Face Sweep Extrude, Rectangle Wire Preview, Box Shell Preview | Picker changes; preview and "Evaluated" treeitem update. Manifest comment says eight examples, arg list declares nine | `G3M:205` (command), `:389-400` (options); `G3D/✏️editor/🎮️dispatch/🦀️.rs` (setActiveExample); probe `PROBE/g3d-edit-export-probe.ts:32-33` |
| 5 | Add node by search | Click canvas, press `/` or `f`, type, Enter | Spotlight opens; node added. Result list not verified | `NG/⌨️keymap/🟦️.ts:59`; `NG/⌨️flow-keys/🟦️.ts:114-117`; `NG/🪄️catalogue-spotlight/🟦️.tsx:106,154`; command "Add Widget" `G3M:213` |
| 6 | Add node from catalogue | Catalogue panel (tab label not located), drag or double-click | Node added at drop point | `G3M:213` (Add Widget); `NG/🪄️catalogue-spotlight/🟦️.tsx:106,154`; `NG/🟦️.tsx:683` |
| 7 | Wire two ports | Drag output port to input port | Wire drawn. Typed wire refusal present; wire-drop insert present | `G3M:208` ("Edit Graph", `nodeGraphEdit`); `TICK/generation3d-command-coverage.md` (editor rows) |
| 8 | Slider drag, live preview | Inspection tab, slider named "Value" (probe), drag or ArrowRight once (0.10 → 0.11) | Value changes; preview re-evaluates. Re-evaluation timing not verified | `NG/🎛️operator-inputs/🟦️.ts:20-22`, `:81-83`, `:98-100` (per `TICK/generation3d-production-gaps.md` row 10); `G3M:215` (setWidgetInput); probe `PROBE/g3d-edit-export-probe.ts:48,65` |
| 9 | Undo and redo | Mod+Z, Mod+Shift+Z; buttons "Undo", "Redo" (History tab) | One undo step per slider drag | `G3M:487-488` (keys); `FW/…/⏪️history-and-host-event-actions/🦀️.rs:46-52`; probe `PROBE/g3d-edit-export-probe.ts:69,71` |
| 10 | Delete | Select, press Delete or Backspace; "Delete Selection" | Selection and its connections removed; Undo restores | `G3M:492` (`delete,backspace`), `:209-210` ("Delete Selection") |
| 11 | Copy, cut, paste | Mod+C, Mod+X, Mod+V (framework keys) | **MISSING in live tree**: framework keys exist (`FW/…/⏪️history-and-host-event-actions/🦀️.rs:178-186`) but the 3D editor has no clipboard handler (grep of `✏️editor/🪟️artifact-editor-impl` finds none). Fix is patch 306, not applied | `TICK/generation3d-command-coverage.md` (copy/cut/paste row) |
| 12 | Duplicate, group, ungroup, reconnect, rename node | Mod+D, Mod+G, F2, etc. (node-graph keys) | **MISSING in live tree**: `nodeGraphEdit` refuses these operations. Fix is patch 306, not applied. F2 renames clusters only | `G3D/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs:60` (refusal, per coverage doc); `TICK/generation3d-command-coverage.md` |
| 13 | Select | Click in viewport; arrow keys move selection between nodes; Enter opens ports | Node selected (viewport and Artifact panel) | pick: `EL/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx:629` (`resolveClickInstanceId`); arrows `G3M:496-504`; `activateSelection` (Enter) per coverage doc |
| 14 | Orbit | Middle drag or Alt+drag; arrow keys orbit 15° | Camera orbits | `EL/🌐️World3dHost/📐️working-plane/🟦️.ts:67` (hint text); `EL/🌐️World3dHost/⌨️keyboard/🟦️.ts:32-38` |
| 15 | Pan and zoom | Right drag or Shift+middle drag; Shift+arrows pan; `+` / `-` zoom | Camera pans or zooms | `EL/🌐️World3dHost/📐️working-plane/🟦️.ts:67-68`; `EL/🌐️World3dHost/⌨️keyboard/🟦️.ts:33-34` (zoom), `:38` (pan) |
| 16 | Fit view | Shift+1 (all), Shift+2 (selection), React canvas only. **No button; wgpu twin MISSING** (patch 424 not applied) | Camera frames model in React build only | `TICK/generation3d-production-gaps.md` row 9; `TICK/generation3d-command-coverage.md` |
| 17 | Show mode | "Set Show Mode" options Shaded, Shaded + edges, Wireframe, Points. Shortcut Mod+Alt+D cycles | Shading changes | `G3M:235` (label), `:278` (options), `:236` and `:494` (cycle, key `mod+alt+d`) |
| 18 | Sun, LOD, camera | "Toggle Sun" (`G3M:243`), "Cycle Lod Mode" Mod+Alt+K (`:495`), "Set Camera" (`:247`) | Sun on/off; LOD cycles; camera set | `G3M:243`, `:247`, `:495`; palette zero-value bug fixed only by patch 305 (not applied) per coverage doc |
| 19 | Export STL (default) | Mod+Shift+E on the canvas (role application "3D preview canvas"); Format "STL Mesh"; Execute button | Download `.stl` | `G3M:226` ("Export Artifact"), `:491` (key), `:385-388` (args, default `stl`); `G3IO/📤️export` via `G3IO/🦀️.rs:344` (`export_document`), row `:58` |
| 20 | Export OBJ, PLY, glTF, GLB | Format "OBJ Mesh", "PLY Mesh", "glTF Mesh", "GLB Mesh (binary glTF)" | Download of each | `G3IO/🦀️.rs:59-62`; probe `PROBE/g3d-formats-probe.ts:79-84` |
| 21 | Export LAS, DWG, PNG, DXF | "LAS Point Cloud", "DWG Drawing", "PNG Image", "DXF Drawing" | Download of each | `G3IO/🦀️.rs:63-66` |
| 22 | Export STEP, JSON, TXT | "STEP Solids"; "Generation JSON" and "Semio Text (whole artifact)" are whole-document formats (re-importable) | Download of each | `G3IO/🦀️.rs:67` (STEP), `:68` (JSON), `:69` (TXT); `G3IO/🦀️.rs` (`is_document_format`, json or txt) |
| 23 | 3MF export and import | None | **MISSING**: no 3MF row in either table. Patches 425-426 not applied | `G3IO/🦀️.rs:57-82` (export and import tables); `TICK/generation3d-production-gaps.md` row 3 |
| 24 | Import mesh, CAD and document files | "Import Artifact…" (Mod+O); picker accepts STL, OBJ, PLY, glTF, GLB, DWG, DXF, STEP, JSON, TXT. Binary STL over about 23 KB refused | Imported file becomes a new source node in the graph | `G3M:225` ("Import Artifact…"), `:490` (`mod+o`); `G3IO/🦀️.rs:135` (accept), `:413` (`import_document`); `G3IO/🔺️mesh-bridge/🦀️.rs:352`; `G3D/✏️editor/🎮️dispatch/🦀️.rs:299-300` |
| 25 | Save and reload persistence | Move a slider, reload | Change still there (browser storage) | same as 2D row 26 |
| 26 | New, open, rename document | No New/Open/Rename Document **command** in the 3D manifest (**MISSING as command**). "Rename Generation" (`G3M:223`) renames a generation, not the document. Browser-document labels exist | Labels only; mount point not located | `FW/…/🗃️browser-documents/🟦️.ts:81`, `:83`, `:85` |
| 27 | Error display on bad input | Import a file with an unsupported extension | Message "generation3d import: `<name>` is not one of this artifact's importable formats". English-only text; display path not verified | `G3IO/🦀️.rs:377`; `TICK/generation3d-production-gaps.md` row 18 |
| 28 | Export progress and cancel | Export a large model | **MISSING**: no progress percentage, no cancel for export | `TICK/generation3d-command-coverage.md` ("Export has no percentage and no cancel") |
| 29 | Dark mode | Follow OS setting; no visible toggle found | Shell sets `data-color-scheme`. **Toggle MISSING** | `FW/…/🎛️platform-prefs/🟦️.ts:13`, `:53`; `FW/…/🎯️shell-actions/🟦️.ts:77` |
| 30 | Mobile width 375 × 812 | Resize, load start page and editor | Start page one column, no overflow. **Editor mobile layout MISSING** (no handler found) | `SITE/⚛️site.tsx:123`; `SITE/🌐️.html:16`; probe `procedural-site-probe.js` (`overflowX`) |

## Discrepancies to resolve before the browser run

1. **2D export formats.** Source lists seven formats (`G2D/🚪️io/📤️export/🗂️formats/🦀️.rs:13`: SVG, PDF, PNG, DXF, DWG, JSON, TXT). `TICK/generation2d-production-gaps.md` row 19 says only four are offered. Trust the source, but confirm in the browser.
2. **Stale 2D probe label.** `PROBE/g2d-text-paint-probe.ts:41` types "Import Document…". The live label is "Import File…" (`G2D/✏️editor/🦀️.rs:215`).
3. **3D labels.** `TICK/generation3d-command-coverage.md` says "Export Model" and "Import File…". Source says "Export Artifact" (`G3M:226`) and "Import Artifact…" (`G3M:225`).
4. **3D JSON and TXT import.** Coverage doc says they are greyed out (fixed by patch 307). The live `IMPORT_FORMATS` already contains both (`G3IO/🦀️.rs:73-82`). Check whether 307 is actually needed.
5. **3D example count.** The manifest comment says eight; the argument list declares nine (`G3M:389-400`).

## Not verified

- Every "expected result" is from reading code. Nothing was compiled, served or clicked.
- Found-but-unverified: save call (row 26 in both tables), bad-input error text (2D row 28, 3D row 27), search result list (rows 5), slider live repaint (rows 8).
- Locations I could not name: the catalogue tab label, the navbar combobox accessible name, the Set Show Mode menu entry text, and the dark-mode toggle label.
