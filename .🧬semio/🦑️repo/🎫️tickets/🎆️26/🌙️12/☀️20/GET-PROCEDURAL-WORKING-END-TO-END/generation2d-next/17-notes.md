# 📥️ 17: drawing file import into generation2d (patch only)

`17-drawing-import.patch`, `patch -p1 -F0`, after the whole `apply-all.sh` list **and after 16**. `apply-all.sh` not edited: append `2d:16-commands-and-clipboard`, then `2d:17-drawing-import`.

## Before (live + stack)
- `import-media` reserved route only writes `params:in` numbers into sliders.
- Shell "Import Document…" opens a document archive as a new document.
- No generation2d command and no draw operator took a drawing file.

## Now
- `importDrawingRequest` ("Import Drawing…" / "Zeichnung importieren…", transfer category) asks for `.svg,.dxf,.dwg,.pdf`; the shell dispatches `importDrawing`.
- `importDrawing` has its own retained factory (public invocation body bound), reads the file in steps (read, then 128 nodes per step) with en/de progress previews, cancellable between steps.
- It adds, in one undoable edit, an `InputNote` holding a scene and a `draw.io.scene` node wired to it (`🚪️io/📥️import/🖊️drawing`).
- New draw operator `draw.io.scene` ("Imported Drawing" / "Importierte Zeichnung"), scene schema `🖍️draw/📥️import/🧬️schema/🔣️.json`.
- Adjustments are shared `Notice`s (en+de): the SVG importer's own, plus `import.drawing.*` (DXF blocks left out, default thin outline for DXF/DWG, PDF text only, hidden layers, raster images, fonts, text size, long lines, skewed gradients, reduced precision).
- Refused only: unknown format, unreadable file, nothing to draw, still too large at 3 digits.

## Tests (written, none run)
- `🚪️io/🧪️tests/📥️drawing-import` (6 cases, plain and data URL): notices, refusals, operator paints, undo restores; SVG cases compared pixelwise with **resvg** painting the source file.
- Draw shared cases (+5 rows), direct table (+1), TS oracle (`d3-polygon`) for `draw.io.scene`.
- Command-surface laws and `🧫️command-arguments` updated.

## Verified
- Applies with `-F0` to a scratch copy of the whole list plus 16 (2026-12-23). Changed Rust parses with rustfmt, JSON loads.
- **Nothing compiled or run.** Checked by reading only.

## Overlaps with 16
`✏️editor/🦀️.rs`, `🕹️play-app-editor`, `🧵️retained-commands`, `🎁️contributions-route`, command-surface laws, `🧫️command-arguments`. 17 is written on top of 16; any later change to 16 in these needs a re-check.

## To run after applying
- Lock refresh: `generation2d-io` gains dxf, semio-drawing-import, semio-drawing-pdf-import, mut-widgets, mut-synapses, flow-flow; `generation2d-editor` gains `2d-io`.
- `repo` tests: draw unit and oracle, generation2d `drawing-import`, `drawing-readback`, editor routes.
- Repackage the draw component and regenerate the draw and generation2d descriptors.

## Open
- File size: the retained command takes 240 KiB of transferred text, about 180 KiB of file as a data URL; the scene must fit 192 KiB. Larger needs a paged import into several document edits or a binary asset the graph references.
- Not checked at runtime: whether a ~190 KiB note passes the `evaluate` request to the draw extension and the node-graph scene bounds.
- Reading the file is one step (the importers are synchronous), so it has no progress or cancel inside it.
- The semio DXF importer drops block references (`INSERT`) and colours, and reads no `SPLINE`/`ELLIPSE`; PDF import is page text only. Both are gaps of the importers, not of this patch.
- DWG and PDF have no case here (binary fixtures).
- No keyboard chord for the import command.

## Review (2026-12-23, by reading; replaces the file-size and draw-evaluation points under "Open")
17 applies with `-F0` after the current list (which now holds 16). Changed Rust parses with rustfmt. Nothing compiled or run.

### A large note did not pass draw evaluation
- An extension request holds 65 536 B (`EXTENSION_REQUEST_CEILING_BYTES`) and carries the scene twice (`inputJson`, and `dependencyJson` with every ancestor's note text), each quote costing 4 B. Scenes above roughly 20 KiB were refused.
- One store edit holds 196 608 B and a document envelope 256 KiB, so the old 192 KiB scene bound could not hold either.

### Fixed in the patch
- The scene is split into parts (≤ 30 720 request-weighted B, ≤ 6 parts, ≤ 96 KiB together), each its own note and `draw.io.scene` node, groups and matrices reopened per part, one undoable edit, `import.drawing.split` notice (en+de).
- The file cap of its own is gone: the shell already sends the file in chunks with progress and cancel; the bound is `COMMAND_MAXIMUM_BYTES` (8 MiB assembled, about 6 MiB of file as a data URL). Only `importDrawing` raises the staging bound; other actions keep the default.
- DXF: `ELLIPSE` as exact arcs, control-point `SPLINE` as exact Béziers (degree ≤ 3, non-rational) or 16 lines per span; layer and canvas extent include them. Case `curves.dxf`; law for splitting.

### Still open
- A drawing whose scene exceeds 96 KiB or 6 parts, or with one shape above a part (a long traced path), is refused. Needs a binary asset the graph references.
- Wiring all parts into one operator again puts every part into one `dependencyJson` and can exceed the request bound. Needs the framework to send long dependency texts as digests, or paged extension requests.
- Reading the file is one synchronous step (also repeated per precision retry): no progress or cancel inside it, possibly long for MiB files. Needs resumable importers.
- DXF still drops `LWPOLYLINE`, `INSERT`/blocks, `HATCH`, `MTEXT`, fit-point-only splines and colours.
- `exportDocument` writes only drawings wired into an output widget; the imported sources are not wired to one.
- Not checked at runtime: the contract's `max_output_bytes` (16 384) and step time against a large emit; no third-party oracle for the DXF curves.
- Also run the semio drawing DXF deserializer tests.

## Size refusals name their numbers (2026-12-23)
- Scene over 96 KiB / 6 parts, or one shape over a part: en+de with actual KiB, limit and reason.
- Upload over the staging bound: the framework's `file-import.size` (message, params `offered`/`maximum`, notice in Rust, TS and the fixture) names the same; 17 therefore also edits `🧰️framework` kernel and command staging.
- Tests written, not run: drawing-import refusal law, file-open-import staging law, framework-notices parity.
