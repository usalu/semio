# 🧭️ Journey coverage, 2026-12-22

Source reading by a Haiku agent; the two mismatches were re-read by the main session. Nothing here was run in a browser.

## Mismatches

- **2D export (real).** The journey expects the tree item "Export Drawing as SVG" to download on Enter. `exportDocument` carries a visible `format` argument, so the shell renders the name with "…" and opens a form (`ShellHelpers/🎛️command-registry/🟦️.tsx:502`, `📝️staged-args/🟦️.tsx:351`). The app offers only SVG although `export_stdio_kinds` lists dxf, json, pdf, png, svg and txt. Owner: 2D session.
- **Ready marker (false alarm).** `🖼️canvas-footer/🟠️footer-items/🟦️.tsx:60-102` sets `dataset.semioOsReady` on the document element with the plugin id. The empty attribute on the inner div of `ShellHost/🟦️.tsx:216` is a duplicate.

## Not covered by any journey

| App | Capability |
|---|---|
| both | Generate mode (generations, form, generate preview); Catalogue panel; adding, removing, connecting and moving nodes; reorganize; undo and redo by keyboard; import; example coverage beyond the ones below |
| 2D | Document and Inspection panels; canvas pointer and wheel; show mode; export to dxf, pdf, png, json, txt |
| 3D | translate, rotate, scale; mesh selection edit and knife; delete selection; show mode and level of detail; arrow navigation; sun and camera; export from the viewer; export to obj, ply, gltf, las, dwg, text; 9 of 11 examples |

Covered examples: 2D Demo; 3D Mesh Workbench and Box Fillet Preview.

## Open until a browser runs

Slider steps (2D 30 to 31, 3D 0.1 to 0.11), visibility of the bottom command panel in the default 2D layout, evaluated row counts (5 and 7), and whether two Execute buttons can be open at once in the 3D export.
