# Shooting DXF export (2026-12-28)

- `exportActiveShotDxf`, `exportAllShotsDxf` follow the PDF route: render request with `format: svg`, file name `.dxf`, converted in `IconRenderHost/📤️export/📐️dxf` from the drawing's own SVG (shared reader `📤️export/📖️drawing`, also used by PDF). Several drawings download as one ZIP. The export request schema is unchanged, the extension selects the container as for PDF.
- DXF: AC1021, millimetres of the sheet, Y up, layers `VISIBLE HIDDEN OUTLINE CUT FILL BACKGROUND` (suffixed `-<source layer>`), `LWPOLYLINE` with lineweight, `DASHED`, solid `HATCH` with holes, sheet and ellipse clipping.
- Choices: black or white lines use ACI 7 so CAD shows them on either background; the background layer is off.
- wgpu renderer has no PDF, so it refuses `.dxf` with the same message.
- Checked with ezdxf 1.4.5 and its audit. Not checked in AutoCAD, LibreCAD, QCAD or Rhino. No Rust compiled or run, no browser check. `🌎️hub/🧩️compositions/🎥️shooting/🧩️component` needs regeneration.
