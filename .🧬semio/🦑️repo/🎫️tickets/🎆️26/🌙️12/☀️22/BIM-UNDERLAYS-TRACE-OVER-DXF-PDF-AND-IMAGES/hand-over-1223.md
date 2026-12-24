# Underlays: hand-over (2026-12-23)

Nothing in Rust is compiled or tested yet. Contract: `design-1222.md`, later sections override earlier ones.

## Apply, in this order
1. `1-drawing-parsers-1223.patch`: DXF and PDF line readers (stdio)
2. `2-underlays-1223.patch`: the BIM feature
3. `3-locks-1223.patch`: eight lock files (hub, `✏️s`, stdio ifc, semio, docx, pdf, BIM model, BIM bridge)
`make-patches.py` rebuilds and checks them. No framework patch is needed.

New crates: `semio-s-artifact-bim-model-underlay-kit`, `-mut-any-193`, `-underlay-commands`. Their lock entries are in patch 3.
Largest crates without tests (limit 262,144 bytes, 32 files): `-bim` 260 KB (249 KB in live), `-entities` 253 KB, `-inferences` 250 KB.

## The five gaps
| Gap | State |
| --- | --- |
| Edit limit | Closed: one import is one edit and one undo, up to 6 MiB stored. By estimate a 30 MB DXF stores 1.4 to 2.7 MB. A 20 MB PDF that is all vectors can pass 6 MiB and is then refused with the number |
| Texts, splines, ellipses, dimensions | Closed, also MTEXT, attributes, leaders, traces, 3D faces, inserts in rows and columns. Hatches: boundaries only |
| Layers off or frozen, paper space, invisible objects | Closed: not stored; the notice counts them |
| Colours and line types | Closed for DXF in windows, sheets, SVG and PDF; light colours are darkened on paper |
| Code pages | Closed for 874 and 1250 to 1258 and `\U+XXXX` |

Later, with the reason:
- hatch filling and patterns: they would multiply the stored size and hide the model
- code pages 932, 936, 949, 950: large tables; such characters show as boxes and the notice says so
- colours and texts of PDF pages: the PDF reader hands out lines only; texts need the outlines of the embedded fonts
- multileaders, shapes inside line types, line weights, tables
- extrusions that are neither up nor down are drawn unprojected

## Try it in the browser
Test files: `make-test-dxf.py` writes them to `🗑️generated/dxf`.
1. Open a saved BIM document and a plan window, press `alt+i`, choose `features.dxf`. Expected: texts with umlauts, spline, ellipse, dimension, a red dashed layer; nothing of the frozen layer or the layout.
2. `cp1252.dxf`: umlauts are right.
3. Draw a wall along a line: it snaps to ends and lines, not to texts.
4. `alt+k` calibrates with two points and a length, `alt+v` moves, opacity, lock and order are in the window's bar.
5. `2500-KB.dxf`: imports; one undo removes it, one redo brings it back; reload keeps it.
6. `over-6-MiB.dxf`: refused, the notice names 6 MiB.

## Known limits
The native window host shows pictures up to 262,144 pixels, larger ones as a frame with a sentence. The viewer decodes in one go and shows storey underlays in its plan only. Tiles are drawn for light paper, so dark colours are faint on a dark canvas. Progressive JPEG is refused. An underlay is named "Underlay N", because the host does not pass the file name.
