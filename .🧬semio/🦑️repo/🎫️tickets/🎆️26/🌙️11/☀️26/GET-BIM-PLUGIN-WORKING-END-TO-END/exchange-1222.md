# exchange: opening IFC, and the underlay design

S = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `S/✏️editor`, R = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## Part 1: opening and saving IFC

### What happened before
Open/drop goes `openNaturalFile` → format catalogue → `s.stdio.ifc` → the stdio IFC editor, never BIM. BIM declared no natural file. In the BIM composition (only the BIM plugin) `.ifc` could not open.

### What changed
- `S/🚪️io/📄️natural-file/🦀️.rs` (new, `pub mod natural` in `S/🚪️io/🦀️.rs`): IFC 2x3 and IFC4 by header; IFC4.3, IFC-XML and ifczip refused (no ifczip support exists in the repo). Omissions become the issue `ifc-import-report` (count and classes, EN/DE, first 200 notes). Saving writes IFC4.
- `E/🖥️play-app/🦀️.rs` (owner refresh-scope, told): five natural-file methods on `BimModelApp`.
- `R/🧱️elements/🏛️ShellHost/🧭️open-with/` (new): who can open a file, and the accessible "open with" dialog (EN/DE). Hosted editor first, else the converting editor (BIM), the format's own editor stays selectable.
- `🔶️scope/🟦️.tsx`, `📂️picked-file-opening` (`resolveOwner` gets file and task, new `admit`, reason `file-too-large`), shell core state and `ShellHost` wiring.
- Converting editors (natural format of another artifact kind) save `<name>-semio.<ext>`, never the original name, with a notice that the format holds less and the document archive keeps everything. Opening says omissions are listed in the issues.
- Tests: `R/🧪️tests/🧭️open-with` (new, added to the vitest engine suites), one chooser test in `💾️natural-scope`; `S/🚪️io/📄️natural-file/{🧫️fixtures,🧪️tests}`.

### Tests
- vitest (natural-scope, open-with, open-secret, picked-file-opening, package-routing): 165/165 with `--testTimeout=60000`; at 5 s two existing Save tests timed out on the loaded machine.
- `💾️media-export-and-natural-files` does not load: `🖌️Paint2dHost/🟦️.tsx` imports a missing `./🖼️images/🟦️.ts` (not this area).
- Rust: written, not compiled, not run. Expected counts were taken with IfcOpenShell from the house (IFC2x3, IFC4) and office fixtures; that our importer reproduces them is unverified.

### Limits and gaps
- Largest file: 8 MiB (host-to-guest transfer ceiling). Parsed, that is far below the 512 MiB guest (estimate, not measured). Office fixture: 1.4 MB.
- Decode runs in one turn: progress and cancel while reading and before decoding, none inside parse/import. Condition not fully met; needs an importer cursor.
- Export notes of `export_ifc4` are not shown; a 2x3 source is saved as IFC4.
- The dialog is not covered by a render test; no typecheck was run.
- BIM component descriptors (`🌎️hub/🧩️compositions/🏙️bim/🧩️component`) are stale (new Open/Save commands).
- BCF import: `bcf::import_bcf` and `resolver_of` exist, no editor command calls them (owner: tools).
- stdio IFC editors declare no natural decode owner, so the default refuses: they likely cannot open any file (stdio).

## Part 2: underlay design (not built)

### What can be reused
- DXF: `parse_dxf_document` (stdio, R12). Modern `LWPOLYLINE` arrives as `Other` with its group codes, so it is decoded here; without it most current drawings would be empty.
- Images: Canvas2d layers already draw `image.src` with `transform`, `opacity`, `visible`. No framework change. PNG/JPEG need only their pixel size.
- PDF: the repo parses PDF but cannot rasterise it. Not supported in the first version; the message says to export the page as PNG or JPEG.
- DWG: closed format. Refused with "save it as DXF in your CAD program".

### Model
The bytes live in the model, because a guest can neither re-read a disk path nor read another document. "Linked" means: underlays refer to one file record, and replacing that record updates all of them.

- `UnderlayFile { name, content }`, `content` = `Drawing { unit_metres?, layers: [{ name, polylines: [{ closed, points }] }] }` or `Image { media_type, width, height, data }`.
- `Underlay { name, file, host: Storey(id) | View(id), position: [x, y], rotation, scale, opacity, locked, visible }`. `position` is where the file origin lands, in model metres; `scale` is metres per file unit (from `$INSUNITS`, else 1; images 0.01 per pixel until calibrated). A storey underlay shows in every plan view of that storey, a view underlay in that view only.
- Mutations: add / replace / remove file; create / delete underlay; place (position, rotation, scale); set appearance (opacity, locked, visible). Removing a storey or view cascades its underlays; removing a used file is refused.
- Calibration is a command, not state: two picked points and a typed length give `scale * length / distance`, the first point staying put. Locked refuses placing and calibrating.

### Behaviour
- Drawn first, beneath all plan linework. Not on sheets or in SVG export.
- Snapping: one pure function returns the world segments of the visible drawing underlays of a plan; the gestures owner adds them to the snap candidates. Arcs and circles are tessellated at import.
- Blocks (`INSERT`) are expanded; text, hatch, spline, dimension are skipped and counted in the import report.
- Quantities, schedules, clash, IFC, glTF and gbXML read typed element maps only, so underlays are outside by construction; one test fixes that for quantities and IFC.
- Limits: 8 MiB per file (the transfer ceiling, small for some real DXF files), 200 000 segments.
- Tests: neutral DXF fixture checked against `ezdxf` if the managed Python has it, else hand-computed points; calibration and transform cases as JSON.

## Update 2026-12-22 (later)
- BIM component descriptors are stale until regenerated: `repo run workspace:components -- describe bim` (check the plugin id with `--all` if refused).
- Underlay design accepted with changes: file content content-addressed and shared by reference (events carry it once; images reach the host through mesh-resources content resources); PDF pages import as vector drawings, only scanned pages are refused; DXF `$INSUNITS` and the PDF page scale propose the scale, two-point calibration stays; bounded parsing, culling by visible area, stated segment budget. Records and mutations wait for the go after the first full compile.
- BCF import belongs to tools (`importIssues`).
- Large IFC and file-taking actions: `ifc-large-files-1222.md`.

## Underlay parsers (live, uncompiled, unrun; not wired to any command yet)
- DXF: `✏️s/🔌️plugins/🗄️stdio/…/🖋️dxf/…/🚪️io/📝️text/📸️snapshot/📐️drawing`. `DxfDrawingCursor` (push/finish, any chunk boundary) gives polylines per layer, `$INSUNITS` as `unit_metres`, skipped entity counts, at most 500 000 segments. LWPOLYLINE, bulges, arcs, circles, nested inserts, mirrored extrusion. DWG and binary DXF are refused. Fixture expectations are worked out by hand: no outside DXF reader is installed (ezdxf is not in the managed Python); the `dxf` crate used by the oracle packages can check them once compiling is available.
- PDF: `…/📖️pdf/…/🧱️base/🚪️io/📥️import/📐️drawing`. `pdf_drawing(snapshot, page)` gives polylines per optional-content layer, crop box and rotation applied, forms expanded; scanned pages are refused. Fixture values computed from pypdf's reading of the same files. The file is parsed by the existing one-piece PDF reader (its natural route is paged up to 16 MiB); only the path extraction is new.
- The PDF unit is paper metres; the drawing scale is not read and is calibrated by two points.
- Segment budget for panning under 16 ms: 100 000 visible segments in the Canvas2d plan is an estimate, not measured (no browser run allowed). The underlay layer must cull by the visible area and measure this before it is stated as fact.
