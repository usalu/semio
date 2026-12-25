# 🖨️ Lane D (sheets and output) in `~/.frz/ccy`: rows 12 and 15 (2026-12-24)

**Nothing is compiled or run in Rust.** Written and syntax-read only. Only the two Python oracles ran. Paths start at the subset root `R`.

## Row 12 North arrow on sheets — written

- `🧬️schema/💡️inferences/📄️sheet-layout/`: `PlacedViewport.north` (`Option<f64>`, radians counter-clockwise from the drawing's up) and `north_of` = site `true_north` − building `rotation`, plan and ceiling-plan viewports of a building on a site only. `dependency` gains `north`, `READS` gains `buildings`, `sites`. `🖼️windows`: `north: None`.
- `🚪️io/📤️export/📄️sheets/`: `✒️ink` (`NorthArrow`, `north_arrow`, `SheetMarks.north_arrows`, under the right end of each plan window; labels `north`, `north_arrow`), `🎨️svg` (group `north` with `data-bearing` and `aria-label`), `📖️pdf`, `🖋️dxf` (layer `sheet-north-arrows`).
- `✏️editor/🎭️modes/✏️edit/🪟️windows/📄️sheet`; labels `sheet_north` (N/N), `sheet_north_arrow` (North arrow/Nordpfeil).
- No new field, mutation, tool or command: derived from the stored angle. IFC already writes true north.
- Law: `🧪️tests/🧫️fixtures/🚪️sheets/🧭️north-arrow` (numpy oracle `🐍️.py`, ran: 5 cases agree), two tests in `✒️ink/🧪️tests`.
- **To do after compiling:** the committed `🚪️sheets/🏠️room` SVG and PDF now lack the arrow of their plan; rewrite with `BIM_BLESS=1`, then run the SVG/PDF oracles.

## Row 15 PNG and JPEG export of views — written

- New crate `semio-s-artifact-bim-model-raster` (`🚪️io/📤️export/🖼️raster`, `🖌️canvas`): own anti-aliased canvas; underlays (drawings and pictures), fills, pens, dashes, texts in the existing single-stroke font; `RasterJob` paints and encodes in steps. PNG and banded JPEG encoders of `semio-framework-pixels` (no new runtime dependency); resolution recorded (`pHYs`, JFIF density).
- Serializers `🧵️serializers/🗿️artifacts/{📷️png/🔖️1.2,📸️jpg/🔖️jfif-1.01}`, mounted in `🚪️io/🦀️.rs`; `BIM_MODEL_EXPORT_STDIO_KINDS` gains `stdio.png`, `stdio.jpg`.
- `exportModel`: formats `png`, `jpg`, arguments `view`, `dpi` (default first drawn view, 150 dpi; at most 16 Mpx), progress and cancel per step; args-bridge, manifest, fault notices (3), EN/DE labels.
- Menu: export group of plan and section (their shown view) and of the 3D window (default view). Keyboard: the `exportModel` command in the palette; no own key binding.
- Laws: `🧫️fixtures/🚪️raster/🖌️canvas` (numpy oracle, ran: 5 cases agree; the canvas algorithm re-run in Python stayed within its tolerance), canvas tests, raster tests that read PNG and JPEG back with the third-party `image` crate (dev-dependency), one command test, updated chrome, io and export-kind tests.

## Partial or limits

- A PNG is compressed in one step (painting and JPEG are sliced); cancel cannot interrupt that step.
- Sheets (whole pages) are not rasterized: the row asks for views. No IFC sheet export.

## For the tree coordinator

- Root `Cargo.toml` member: `R/🚪️io/📤️export/🖼️raster/📦️packages/🦀️rust`; `📋️build-owners.json` entry for `semio-s-artifact-bim-model-raster`; `Cargo.lock`. The BIM workspace `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml` (members around line 52, not edited by this lane) and its lock need the crate too; check `📦️packages/🦀️rust/📜️script.ts` there.
- New edges: `export-commands` → raster, `io` (`🚪️io/📦️packages`) → raster (manifests already edited). Dev-dependency `image` 0.25.10 (`png`, `jpeg`), already in the lock.
- The raster crate manifest was composed by hand from its neighbours; expect missing or unused entries on first compile.

## Needed from other lanes

None. Touched shared files with small edits only: args-bridge, manifest, fault notices, two label files, chrome, `🚪️io/🦀️.rs`, `🧬️schema/🦀️.rs`.

## Second reading (2026-12-24, by reading only; nothing compiled)

- North arrow: sign is right. `true_north` is counter-clockwise from site +y (IFC writer, gbXML agree), the drawing angle is `true_north - rotation`, bearing is its negation; SVG, PDF, DXF and the sheet window draw the same marks. Oracle re-run: 5 cases agree.
- Fixed in raster: MEP service colours (the SVG `tint`) were missing; hidden and own-pen dashes on region outlines were missing; underlays of a cropped view are now clipped to the crop, as in the SVG; a side above 16,384 px is refused up front (the JPEG encoder's limit) instead of failing after painting.
- Fixed: the three `bim.export.*` picture codes were missing in `✏️editor/🧪️tests/📣️fault-notices/🔣️.json`. That test may still fail on other lanes' codes.
- Differences from the SVG that remain: no view title above the picture; texts use the single-stroke font (no `Δ`, `↑`, `↓`: drawn as the missing-glyph box).
- Not checked: the north arrow reaches up to about 15 mm below its window and the layout findings do not reserve that room.

## Second round (2026-12-24)

**Rust not compiled or run.** Written; `rustfmt` parses the touched files. Paths start at `R`.

### Rows 12 and 15, what a user sees

- **Title on PNG/JPEG:** `🚪️io/📤️export/🖼️raster` paints the view name above the drawing as the SVG drawing sheet does (title band 8 mm, 5 mm bold); `exportModel` argument `title` (default on), a toggle in the command palette (args-bridge, manifest, label "View title"/"Ansichtstitel"). Law: two raster tests.
- **Symbols (Δ Σ Ω π ← ↑ → ↓ ↔ ↕ ⇐ ⇒ √ ∞ ≈ ≠ ≤ ≥ ⌒ ▲ △ ▼ ▽):** 23 glyphs added as strokes to `🖇️underlay-kit/🔤️stroke-font/🔣️.json` (so the pictures draw them); font fixture regenerated by its Python reference (existing cases unchanged, one new). PDF draws every non-WinAnsi character the stroke font has as paths (`runs`, `symbols` in `📖️pdf`; new dependency sheets → underlay-kit, manifest edited). SVG keeps the real characters in `<text>` (the viewer's font shows them; not turned into paths, which would lose the text). Law: PDF test.
- **Room for the north arrow:** `📄️sheet-layout` owns the arrow's size (`NORTH_*`, moved from ink), `PlacedViewport::north_box`/`footprint`; outside-frame, title-block and overlap findings include it. Law: one sheet-layout test. The GEOS oracle `🧪️tests/📄️infer-bim-1-sheets/🐍️.py` got the same footprint but **could not run** (`shapely` not installed); by hand the committed room findings do not change.
- **PNG in slices:** `PngRowEncoder` of `semio-framework-pixels`, 64 chunks per step, progress; cancel drops the job between steps like the other exports. Law: one raster test (several steps, decoded by `image`).

### Row 27 OBJ, STL, COBie (written)

- `🚪️io/📤️export/🔺️mesh`: OBJ (object per element, group per storey) and ASCII STL from the glTF scene, metres, z up; serializers `🗽️obj/🔖️3.0`, `🔺️stl/🔖️ascii`; kinds `stdio.obj`, `stdio.stl`.
- `🚪️io/📤️export/📒️cobie`: XLSX with Contact, Facility, Floor, Space, Zone, Type, Component, System (assets: windows, doors, family components).
- `exportModel` formats `obj`, `stl`, `cobie`; 3D window export menu; EN/DE labels and notices.
- Laws: `🧪️tests/🧫️fixtures/🚪️handover/🔺️mesh` (Python writer; three.js `OBJLoader`/`STLLoader` oracle **ran and agrees**), `…/📒️cobie` (columns and references; `zipfile` reader, run only against a synthetic workbook; the Rust test writes the real one with `BIM_COBIE_OUT`).
- **Partial:** COBie has no Attribute, Assembly, Connection, Spare, Resource, Job, Document, Coordinate or Issue sheets; `CreatedOn` is `n/a` (the model stores no date); a model with several buildings gets one Facility row each, though COBie expects one per file; duct and pipe runs are not components. OBJ has no materials. No IFC mapping applies.
- No new crate; no new external dependency. A command-palette-only path for `title`; no own key bindings.

### To check after compiling

- Sheet tests that expect no findings for plans on a site may now report the arrow's room.
- Bless the room SVG/PDF as noted above.

### Second reading of round two (2026-12-24, by reading only; nothing compiled or run, `rustfmt` parses the COBie file)

- Checked without finding a defect: sliced PNG deflate stream (header once, stored fallback keeps bit position, Adler over all blocks, `pHYs`), OBJ/STL coordinates (the site origin is added back in `f64`; the axis swap keeps winding), sheets → underlay-kit edge (no cycle), `title`/`cobie`/`obj`/`stl` in manifest, args-bridge, chrome and both languages.
- Fixed: a COBie `SpaceNames` or `ComponentNames` list longer than an Excel cell (32,767 characters) gave a broken workbook; it now continues in further rows with numbered names (one new unit test).
- Left: OBJ, STL and COBie are written in one step (no progress or cancel inside it), like the other single-file codecs; the GEOS sheet oracle still has not run.

### OBJ, STL and COBie in slices (2026-12-24, nothing compiled or run; `rustfmt` parses the touched files)

- `exportModel` drives pictures, meshes and the workbook through one `SliceJob` (progress, cancel between steps; reference job and mounted work). One-step export runs the same job, so the bytes are the same.
- `gltf::scene::SceneJob` plans the nodes and meshes one element per unit (`build` runs it; node order unchanged). `mesh::MeshJob` writes per triangle. `cobie::CobieJob` writes one row or 4096 bytes per unit through `StoredZipStream`: the workbook is now stored uncompressed (larger file).
- Still one step each: the COBie row collection, the package skeleton and the final base64.
- New edge `io` → `s.stdio.zip` (`io` manifest, `model/Cargo.toml` workspace dependency); `Cargo.lock` needs the entry.
- Laws: one step per unit equals at once (mesh, COBie, the latter also against the codec's parts up to tag whitespace), cancel then restart (export command). Also fixed: a picture export's progress no longer drops after the analysis.
