# 🔍️ Artifact import/export mesh audit (read-only)

Scope: `✏️s/🔌️plugins/` draw, layout, raster, note, writer, animate, shooting, sequence, forms, playbook, space (home, space), demonstrator (playground), sourcing (curation). Read-only: no source edits, no builds, no git.

Base for paths below: `P` = `✏️s/🔌️plugins/`. Subset IO root for each artifact `IO` = `<plugin>/🗿️artifacts/<artifact>/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`.

Legend:
- **IO** = registered through `semio_os_kernel::io::io_mechanism` (`IoEntry`, built by `serializer_entry`/`deserializer_entry`). Only this channel feeds the conversion graph.
- **CMP** = legacy `ComposerEntry` channel (`composer_entry_of`, `ComposerEntry {writes, reads, compose}`), wired through `.composers(...)`. It is NOT read by `io_route`.
- **OWN** = owned-serialization factory (`OWNED_FACTORY`). The sync `serialize` of that leaf returns `owned_only_refusal`; the real bytes come from the owned export job.
- **stub** = leaf with an empty `pub fn register() {}` and no real impl.

---

## 0. How the graph is built (verified)

| Fact | Evidence |
|---|---|
| `io_route` and `resolve_route` read only the `io_mechanism` registry. | `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs:519-526` |
| Router graph is filled from `io_mechanism::io_entries()` descriptors (`list-io-entries`). | `🧰️framework/.../🔌️plugin/🖥️host/🧭️routers/🚪️io-router/🦀️.rs:210-268`; `🔌️plugin/⚛️reactor/💼️jobs/🦀️.rs:714` |
| Production `io_register` call: per subset `io.entries`, from the declaration tree. | `🧰️framework/.../🔌️plugin/🧩️extension/🛬️lifted/🌳️tree/🦀️.rs:120` (`for batch in io_batches`). Subset `io: crate::io()` in each artifact `🦀️.rs`. |
| `.composers(...)` (ComposerEntry) goes to `ArtifactAssemblyRegistryPlan.composer_entries` and legacy `io::register_composer_entries`/`io_dispatch`, not to the graph. | `🔌️plugin/📜️declaration/📇️registration/🦀️.rs:202`; `🔌️plugin/🦀️.rs:165`; `🔌️plugin/🚪️io/🦀️.rs:71-195` |
| **Semio hubs `s.stdio.semio@v1/<subset>` (drawing, image, document, presentation, text, table, video, animation, flow, ...) are all CMP, not IO.** | `P/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/*/🚪️io/**` use `deserializer_entry_of`/`serializer_entry_of` (e.g. `🖼️image/🚪️io/📥️import/🦀️.rs:80-94`). Only 🗄️stdio `🏗️ifc` uses IO. |
| Consequence: **no in-scope artifact has an IO edge to or from any semio hub.** | Section 3 |

Artifact channel summary:

| Artifact | Dialect (exact, where read) | Snapshot type | Channel | Registered in graph |
|---|---|---|---|---|
| draw | `s.draw.drawing@1/*` | `DrawingSnapshot` (layered vector canvas: nodes, styles, assets) | IO | yes (`🖍️drawing/🦀️.rs:100-137`) |
| note | `s.note.note@1/*` | `NoteSnapshot` (blocks of text, figures) | IO | yes (`🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🦀️.rs:31`) |
| writer | `s.writer.writer@1/*` | `WriterSnapshot` (rich text document) | IO | yes (`✒️writer/.../🚪️io/🦀️.rs:11-40`) |
| animate | `s.animate.presentation@1/*` | `PresentationSnapshot` (slides, tiles, animation) | IO | yes (`🎞️animate/.../🎬️presentation/.../🚪️io/🦀️.rs:19-51`) |
| sequence | `s.sequence.sequence@1/*` | `SequenceSnapshot` (steps, edges) | IO | yes (`🎬️sequence/.../🚪️io/🦀️.rs:18-52`) |
| forms | `s.forms.forms@1/*` (standard not read) | `FormsSnapshot` (steps, questions, responses) | IO | yes (`📋️forms/.../🚪️io/🦀️.rs:19-51`) |
| sourcing | `s.sourcing.curation@1/*` | `CurationSnapshot` (curated media/items) | IO | yes (`🪵️sourcing/🗿️artifacts/🗂️curation/.../🚪️io/🦀️.rs:23-55`) |
| layout | `s.layout.layout@1/*` (`LAYOUT_DIALECT`, `🧬️schema/🦀️.rs:390`) | `LayoutSnapshot` (pages, layers, stories) | CMP | **no** (`composers(...)` at `📏️layout/.../🦀️.rs:158`) |
| raster | `s.raster.raster` (`RASTER_DIALECT`, `🧬️schema/🖼️asset-content-and-patch/🦀️.rs:209`) | `RasterSnapshot` (layered bitmaps, assets) | CMP | **no** (`composers` at `🖨️raster/🗿️artifacts/🖨️raster/🦀️.rs:96`) |
| shooting | `s.shooting.shooting@1/*` (`🎥️shooting/.../👁️viewer/🦀️.rs:138`) | `ShootingSnapshot` (scene, cameras, shots) | CMP | **no** (`composers` at `🎥️shooting/.../🦀️.rs:143`) |
| playbook | `s.playbook.playbook@1/*` (`🧬️mutations/🦀️.rs:109`) | `PlaybookSnapshot` (steps, pilots) | none wired | **no**: `io_declaration()` sets `entries: &[]` (`📖️playbook/.../🦀️.rs:50-60`), and `entries()` (`🚪️io/🦀️.rs:130`) has no caller |
| home (space) | `s.space.home` (`HOME_DIALECT`, `✏️editor/🦀️.rs:785`) | `SHomeSnapshot` | CMP | **no**; `composers(...)` at `🪐️space/.../🏠️home/...:845` is wired, but only to the CMP channel |
| space index | `s.space.space` (`SPACE_INDEX_DIALECT`, `🧬️schema/🦀️.rs:49`) | index of collections | CMP (empty) | no converters (`🚪️io/🦀️.rs:7-8`, empty) |
| playground (demonstrator) | `s.demonstrator.playground@1` (`✏️editor/🦀️.rs:367`) | `PlaygroundSnapshot` | CMP | **no**; `composers(...)` at `🎪️playground/.../🦀️.rs:296` wired to CMP only |

---

## 1. IO-registered artifacts: edges (one row per edge)

Column meanings: `dir` = export (artifact -> foreign) or import (foreign -> artifact). `leaf` = path under `IO`. `fidelity` from the leaf `const FIDELITY`. `real` = whether `serialize`/`deserialize` do real work (sync path).

### 1.1 draw (`🖍️draw/🗿️artifacts/🖍️drawing`)

| dir | counterpart (foreign dialect) | leaf (under `IO`) | fidelity | registered | real |
|---|---|---|---|---|---|
| export | svg 1.1 (`s.stdio.svg@1.1`) | `📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` | Lossy | IO (`🖍️drawing/🦀️.rs:115`) | OWN only (sync refuses) |
| export | pdf 1.4 (`s.stdio.pdf@1.4`) | `.../📖️pdf/🔖️1.4/✳️any/🦀️.rs` | Lossy | IO (`:116`) | OWN only |
| export | png 1.2 | `.../📷️png/🔖️1.2/✳️any/🦀️.rs` | Lossy | IO (`:117`) | OWN only |
| export | json rfc8259 | `.../🔣️json/🔖️rfc8259/✳️any/🦀️.rs` | Exact | IO (`:118`) | yes |
| export | dwg ac1018 | `.../🖊️dwg/🔖️ac1018/✳️any/🦀️.rs` | Lossy | IO (`:121`) | OWN only |
| export | dxf r12 | `.../📐️dxf/🔖️r12/✳️any/🦀️.rs` | Lossy | IO (`:122`) | OWN only |
| export | txt utf-8 | `.../🔤️txt/🔖️utf-8/✳️any/🦀️.rs` | Lossy | IO (`:123`) | OWN only |
| import | json rfc8259 | `📥️import/🧩️deserializers/🗿️artifacts/🔣️json/...` | Exact | IO (`:119`) | yes |
| import | svg 1.1 | `📥️import/.../🎨️svg/🔖️1.1/✳️any/🦀️.rs` (+ `📄️document/`, `🎨️style/`, `🛤️path/`, `↗️transform/`) | Semantic | IO (`:120`) | yes (910-line document parser) |
| hub-in / hub-out | `s.stdio.semio@v1/drawing` | none | - | **none** | - |

- Owned-path export factories live in `📤️export/📦️owned/🦀️.rs` (SVG, PDF, PNG, DXF, DWG, TXT, JSON factories). The sync `run` of those six returns `owned_only_refusal`, so `io_route` + `io_run` alone cannot produce them.
- Missing edges: no png import, no pdf import, no dwg/dxf/txt import; no hub edge.

### 1.2 note (`🗒️note/🗿️artifacts/🗒️note`)

| dir | counterpart | leaf (under `IO`) | fidelity | registered | real |
|---|---|---|---|---|---|
| export | svg 1.1 | `📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` | Lossy | IO (`io/🦀️.rs:409`) | yes |
| import | svg 1.1 | `📥️import/.../🎨️svg/🔖️1.1/✳️any/🦀️.rs` | Lossy | IO (`:410`) | degenerate: dumps truncated raw XML into one text block (leaf header says so) |
| export | pdf 1.4 base | `📤️export/.../📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs` | Lossy | IO (`:411`) | yes |
| import | pdf 1.4 base | `📥️import/.../📖️pdf/🔖️1.4/🧱️pdf-page-text/🦀️.rs` | Lossy | IO (`:412`) | yes |
| export | png 1.2 | `📤️export/.../📷️png/🔖️1.2/✳️any/🦀️.rs` | Lossy | IO (`:413`) | yes |
| import | png 1.2 | `📥️import/.../📷️png/🔖️1.2/✳️any/🦀️.rs` | Lossy | IO (`:414`) | yes (decodes binary) |
| export | json rfc8259 | `📤️export/.../🔣️json/...` | Exact | IO (`:415`) | yes |
| import | json rfc8259 | `📥️import/.../🔣️json/...` | Exact | IO (`:416`) | yes |
| export | dwg ac1018 | `📤️export/.../🖊️dwg/...` | Lossy | IO (`:417`) | yes (svg -> polylines) |
| import | dwg ac1018 | `📥️import/.../🖊️dwg/...` | Lossy | IO (`:418`) | yes |
| export | dxf r12 | `📤️export/.../📐️dxf/...` | Lossy | IO (`:419`) | yes |
| import | dxf r12 | `📥️import/.../📐️dxf/...` | Lossy | IO (`:420`) | yes |
| hub-in / hub-out | document / text / drawing | none | - | **none** | - |

- Helper, not registered: `note_document_to_drawing_snapshot` (`🚪️io/🦀️.rs:181`) -> `SemioDrawingSnapshot`; `text_snapshot_from_paragraphs` / `paragraphs_from_text_snapshot` (`🧬️schema/🦀️.rs:664,690`) -> `SemioTextSnapshot`.
- Unconfirmed: `decode_png(` at artifact root `🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs:46` is used for a PNG path outside the graph; reachability not traced.

### 1.3 writer (`✒️writer/🗿️artifacts/✒️writer`)

| dir | counterpart | leaf (under `IO`) | fidelity | registered | real |
|---|---|---|---|---|---|
| import | txt utf-8 | `📥️import/.../🔤️txt/🔖️utf-8/✳️any/🦀️.rs` | Lossy | IO (`io/🦀️.rs:31`) | yes |
| export | txt utf-8 | `📤️export/.../🔤️txt/...` | Lossy | IO (`:32`) | yes |
| import | json rfc8259 | `📥️import/.../🔣️json/...` | Exact | IO (`:33`) | yes |
| export | json rfc8259 | `📤️export/.../🔣️json/...` | Exact | IO (`:34`) | yes |
| import | md commonmark | `📥️import/.../📝️md/🔖️commonmark/...` | Lossy | IO (`:35`) | yes |
| export | md commonmark | `📤️export/.../📝️md/🔖️commonmark/...` | Lossy | IO (`:36`) | yes |
| import | pdf 1.4 base | `📥️import/.../📖️pdf/🔖️1.4/🧱️pdf-page-text/...` | Lossy | IO (`:37`) | yes |
| export | pdf 1.4 base | `📤️export/.../📖️pdf/🔖️1.4/🧱️pdf-page-text/...` | Lossy | IO (`:38`) | yes (single text page) |
| import | docx ecma-376 | `📥️import/.../📜️docx/🔖️ecma-376/...` | Lossy | IO (`:39`) | yes |
| export | docx ecma-376 | `📤️export/.../📜️docx/🔖️ecma-376/...` | Lossy | IO (`:40`) | yes (paragraph per line) |
| hub-in / hub-out | document | none | - | **none** | - |

- Helpers, not registered: `document_snapshot_from_text` / `text_from_document_snapshot` (`🧬️schema/🦀️.rs:699,707`) -> `SemioDocumentSnapshot`.

### 1.4 animate (`🎞️animate/🗿️artifacts/🎬️presentation`)

| dir | counterpart | leaf (under `IO`) | fidelity | registered | real |
|---|---|---|---|---|---|
| export | json rfc8259 | `📤️export/.../🔣️json/...` | Exact | IO (`io/🦀️.rs:32`) | yes |
| import | json rfc8259 | `📥️import/.../🔣️json/...` | Exact | IO (`:33`) | yes (binary json pack) |
| export | pdf 1.4 | `📤️export/.../📖️pdf/🔖️1.4/✳️any/🦀️.rs` | Lossy | IO (`:34`) | yes |
| import | pdf 1.4 | `📥️import/.../📖️pdf/🔖️1.4/✳️any/🦀️.rs` | Lossy | IO (`:35`) | yes |
| export | txt utf-8 | `📤️export/.../🔤️txt/...` | Exact | IO (`:36`) | yes (`serialize_dsl_txt`) |
| import | txt utf-8 | `📥️import/.../🔤️txt/...` | Exact | IO (`:37`) | yes |
| hub-in / hub-out | presentation | none | - | **none** | - |

- Helpers, not registered: `presentation_snapshot_from_source_tiles` / `source_tiles_from_presentation_snapshot` (`✏️editor/⚙️engine/📷️camera/🦀️.rs:357,377`) -> `SemioPresentation`; `animate_presentation_document_json_to_svg` (`io/🦀️.rs`, same file as `io()`) -> svg text.

### 1.5 sequence (`🎬️sequence/🗿️artifacts/🎬️sequence`)

| dir | counterpart | leaf (under `IO`) | fidelity | registered | real |
|---|---|---|---|---|---|
| export | csv rfc4180 | `📤️export/.../📊️csv/🔖️rfc4180/...` | Lossy | IO (`io/🦀️.rs:31`) | yes (`try_to_host_snapshot`) |
| import | csv rfc4180 | `📥️import/.../📊️csv/🔖️rfc4180/...` | Lossy | IO (`:32`) | yes |
| export | md commonmark | `📤️export/.../📝️md/...` | Canonical | IO (`:33`) | yes |
| import | md commonmark | `📥️import/.../📝️md/...` | Canonical | IO (`:34`) | yes |
| export | json rfc8259 | `📤️export/.../🔣️json/...` | Exact | IO (`:35`) | yes |
| import | json rfc8259 | `📥️import/.../🔣️json/...` | Exact | IO (`:36`) | yes |
| export | txt utf-8 | `📤️export/.../🔤️txt/...` | Exact | IO (`:37`) | yes |
| import | txt utf-8 | `📥️import/.../🔤️txt/...` | Exact | IO (`:38`) | yes |
| hub-in / hub-out | flow / table | none | - | **none** | - |

- Helpers, not registered: `sequence_content_snapshot_from_working` / `working_from_sequence_content_snapshot` (`🧬️schema/🦀️.rs:347,354`) -> `SemioFlowSnapshot`.
- Unconfirmed: `import_media` (`🎬️sequence/.../🦀️.rs:259`) and `"import-media"` command (`:13`) route not traced.

### 1.6 forms (`📋️forms/🗿️artifacts/📋️forms`)

| dir | counterpart | leaf (under `IO`) | fidelity | registered | real |
|---|---|---|---|---|---|
| export | json rfc8259 | `📤️export/.../🔣️json/...` | Exact | IO (`io/🦀️.rs:32`) | yes |
| import | json rfc8259 | `📥️import/.../🔣️json/...` | Exact | IO (`:33`) | yes |
| export | csv rfc4180 | `📤️export/.../📊️csv/🔖️rfc4180/...` | Lossy | IO (`:34`) | yes |
| export | xlsx ecma-376 | `📤️export/.../📕️xlsx/🔖️ecma-376/...` | Lossy | IO (`:35`) | yes |
| export | zip 2.0 | `📤️export/.../🎒️zip/🔖️2.0/...` | Exact | IO (`:36`) | yes |
| import | zip 2.0 | `📥️import/.../🎒️zip/🔖️2.0/...` | Exact | IO (`:37`) | yes |
| import | csv rfc4180 | none | - | **missing** | - |
| import | xlsx ecma-376 | none | - | **missing** | - |
| hub-in / hub-out | table | none | - | **none** | - |

- Helpers, not registered: `forms_results_from_responses` (`🚪️io/💾️binary/📸️snapshot/🦀️.rs:400`) -> `SemioTableSnapshot`; `semio_value_from_dsl` / `dsl_from_semio_value` (`:135,151`) -> `SemioValue`.

### 1.7 sourcing (`🪵️sourcing/🗿️artifacts/🗂️curation`)

| dir | counterpart | leaf (under `IO`) | fidelity | registered | real |
|---|---|---|---|---|---|
| export | zip 2.0 | `📤️export/.../🎒️zip/🔖️2.0/...` | Exact | IO (`io/🦀️.rs:36`) | yes (`encode_document_archive`) |
| import | zip 2.0 | `📥️import/.../🎒️zip/🔖️2.0/...` | Exact | IO (`:37`) | unconfirmed: leaf header of the sibling json leaf calls zip/png/stl/obj "pre-existing non-functional stubs"; zip body not fully read |
| export | json rfc8259 | `📤️export/.../🔣️json/...` | Exact | IO (`:38`) | yes |
| import | json rfc8259 | `📥️import/.../🔣️json/...` | Exact | IO (`:39`) | yes (`deserialize`, structural) |
| export | txt utf-8 | `📤️export/.../🔤️txt/...` | Exact | IO (`:40`) | yes |
| import | txt utf-8 | `📥️import/.../🔤️txt/...` | Exact | IO (`:41`) | yes |
| hub-in / hub-out | none | none | - | **none** | - |

- Unconfirmed: `import_media` (`🪵️sourcing/.../🦀️.rs:212`) route not traced.

---

## 2. CMP-only artifacts: converters (not in the graph)

All rows here are `ComposerEntry`. `io_route` cannot see them. Leaves with `register() {}` are listed in the next table.

### 2.1 layout (`📏️layout/🗿️artifacts/📏️layout`)

| dir | counterpart (writes / reads) | implementation | registered | fidelity |
|---|---|---|---|---|
| export | pdf 1.7 (`s.stdio.pdf@1.7`) <- layout | `compose_binary_interchange` -> `interchange::export_document("pdf")` | CMP `io/🦀️.rs:211` | n/a |
| export | step ap214 <- layout | `compose_binary_interchange("step")` | CMP `:212` | n/a |
| export | idml 8.0 <- layout | `compose_binary_interchange("idml")` | CMP `:213` | n/a |
| export | svg 1.1 <- layout | `compose_page_projection("svg")` | CMP `:214` | n/a |
| export | json rfc8259 <- layout | `compose_export_json` -> `export::...::json::serialize_text` | CMP `:215` | n/a |
| export | png 1.2 <- layout | `compose_page_projection("png")` | CMP `:216` | n/a |
| export | dxf r12 <- layout | `compose_page_projection("dxf")` | CMP `:217` | n/a |
| export | dwg (`ac1024` in the CMP dialect, `ac1018` in draw/note) <- layout | `compose_page_projection("dwg")` | CMP `:218` | n/a; dialect-version mismatch |
| import | json rfc8259 -> layout | leaf `📥️import/.../🔣️json/...` is `pub fn register() {}` | none | stub |
| import | dxf r12 -> layout | leaf calls `layout_import_sources_from_format("dxf")` (analysis only, no `Deserializer`) | none | not a converter |
| import | svg 1.1 -> layout | same, `"svg"` | none | not a converter |
| import | dwg ac1018 -> layout | same, `"dwg"` | none | not a converter |
| export | json leaf | `📤️export/.../🔣️json/...` | `register() {}` stub; the real work is in CMP compose_export_json | stub |
| hub-in / hub-out | drawing / document | none | - | **none** |

- Editor bypass: `import-file` (`✏️editor/🎮️commands/📂️import-file/🦀️.rs:46-50`) accepts only `data:` payloads and calls `canvas_drop::place_file`. It places a file, it does not convert a format.
- Helpers: `layout_import_sources_from_format` (`🦀️.rs:105`), `import_document`/`import_story`/`import_styles`/`import_graphics` (`🪟️`/`📦️idml`).

### 2.2 raster (`🖨️raster/🗿️artifacts/🖨️raster`)

| dir | counterpart | implementation | registered | fidelity |
|---|---|---|---|---|
| export | gif 87a | `compose_export_gif` (CMP `io/🎹️derived-composition-and-registry/🦀️.rs:229`) | CMP | n/a |
| export | svg 1.1 | `compose_export_svg` (`:230`) | CMP | n/a |
| export | jpg jfif-1.01 | `compose_export_jpg` (`:231`) | CMP | n/a |
| export | png 1.2 | `compose_export_png` (`:232`) | CMP | n/a |
| export | json rfc8259 | `compose_export_json` (`:233`) | CMP | n/a |
| export | bmp v3 | `compose_export_bmp` (`:234`) | CMP | n/a |
| export | tiff 6.0 | `compose_export_tiff` (`:235`) | CMP | n/a |
| import | png, jpg, gif, bmp, tiff, svg, json, dwg | leaves are all `pub fn register() {}` (16 leaves: 8 import + 8 export) | none | stub |
| import | (all) | no import ComposerEntry exists | none | missing |
| hub-in | image (`s.stdio.semio@v1/image`) | the reverse hop is on the stdio CMP channel: `🗄️stdio/.../🖼️image/🚪️io/📥️import/🦀️.rs:86-94` (`deserializer_entry_of::<SemioImageFromPng/Jpg/Gif/Bmp/Tiff>`), i.e. png/jpg/gif/bmp/tiff -> image hub, CMP only | none in graph | n/a |
| hub-out | image | `🌉️semio-bridge/🦀️.rs:38,50,61,69,81,95,101` (`semio_image_from_format`, `semio_image_to_format`, `semio_image_from_png_bytes`, `png_bytes_from_semio_image`, `semio_image_snapshot_from_raster_asset`, `raster_asset_from_semio_image_snapshot`); not registered | none | - |

- Editor bypass: `import-png` (`✏️editor/🎮️commands/📥️import-png/🦀️.rs`) returns a file request with `import_action: "importPngFile"`. The handler `import-png-file` (`📄️file/🦀️.rs:25-27`) returns `Err("raster.import.requires-retained-work")`. Always-error on that path.
- Editor bypass: `import-media` (`🖨️raster/.../🦀️.rs:275`) uses `decode_png/decode_jpg/decode_gif/decode_bmp/decode_tiff` (`:11-12,63,118,190`); reachability unconfirmed.
- `import_stdio_kinds()` (`🚪️io/🦀️.rs:18`) advertises 8 import kinds and `export_stdio_kinds()` 7; they are not backed by graph entries.

### 2.3 shooting (`🎥️shooting/🗿️artifacts/🎥️shooting`)

| dir | counterpart | implementation | registered | fidelity |
|---|---|---|---|---|
| export | json rfc8259 | `compose_export_json` | CMP `io/🦀️.rs:122` | n/a |
| export | txt utf-8 | leaf `📤️export/.../🔤️txt/...` is `register() {}` | none | stub |
| import | json rfc8259 | leaf `📥️import/.../🔣️json/...` is `register() {}` | none | stub |
| import | txt utf-8 | leaf `📥️import/.../🔤️txt/...` is `register() {}` | none | stub |
| export | json leaf | `📤️export/.../🔣️json/...` `register() {}` | stub; real logic in CMP compose | stub |
| hub-out | drawing / image | `📝️text/📸️snapshot/🦀️.rs:116` `shooting_scene_to_semio_drawing` -> `SemioDrawingSnapshot`; `:244` `shooting_drawing_to_svg_text`; emblem helpers `💾️binary/🦀️.rs:591-694` -> `SemioImageSnapshot`; none registered | none | - |

- Editor commands `import-snapshot-json` (`✏️editor/🦀️.rs:98`), `import-asset` (`:118`), `import-asset-request` (`:130`): the handler modules were not located, so their converter role is unconfirmed.

### 2.4 playbook (`📖️playbook/🗿️artifacts/📖️playbook`)

| dir | counterpart | implementation | registered | fidelity |
|---|---|---|---|---|
| export | txt utf-8 | `compose_export_txt` (CMP `🚪️io/🦀️.rs:135`) | **not wired**: `entries()` (`:130`) has no caller and `io_declaration()` uses `entries: &[]` (`🦀️.rs:60`) | n/a |
| export | json rfc8259 | `compose_export_json` (CMP `:136`) | not wired | n/a |
| export | txt / json leaves | `📤️export/.../🔤️txt/...`, `🔣️json/...` are `register() {}` | none | stub |
| import | json rfc8259 | leaf `📥️import/.../🔣️json/...` `register() {}` | none | stub |
| import | txt utf-8 | leaf `📥️import/.../🔤️txt/...` `register() {}` | none | stub |
| hub-out | flow | `🧬️schema/🧬️mutations/🦀️.rs:197` `flow_content_snapshot_from_steps` -> `SemioFlowSnapshot`; `:178,187` node/edge builders; not registered | none | - |

### 2.5 space: home (`🪐️space/🗿️artifacts/🏠️home`) and space index (`🪐️space/🗿️artifacts/🪐️space`)

| dir | counterpart | implementation | registered | fidelity |
|---|---|---|---|---|
| export | zip 2.0 | `compose_export_zip` (CMP `io/🦀️.rs:148`) | CMP, wired via `.composers` `:845` | n/a |
| export | json rfc8259 | `compose_export_json` (CMP `:149`) | CMP, wired | n/a |
| export | zip leaf `📤️export/.../🎒️zip/🔖️2.0/...` | `register() {}` | none | stub |
| export | json leaf | `📤️export/.../🔣️json/...` `register() {}` | none | stub |
| export | txt leaf | `📤️export/.../🔤️txt/...` `register() {}` | none | stub |
| import | json, zip, txt leaves | all `register() {}` | none | stub; no import ComposerEntry exists |
| space index | (none) | `io_registry_entries` returns `&[]` (`🪐️space/.../🚪️io/🦀️.rs:7-8`) | - | no converters |
| hub-in / hub-out | none | none | - | **none** |

- Editor command `import-space` (`✏️editor/🎮️commands/📥️import-space/🦀️.rs`, also `home/...:20,70`): not traced; unconfirmed.

### 2.6 demonstrator: playground (`🎪️demonstrator/🗿️artifacts/🎪️playground`)

| dir | counterpart | implementation | registered | fidelity |
|---|---|---|---|---|
| export | zip 2.0 | `compose_export_zip` (CMP `io/🦀️.rs:124`) | CMP, wired `:296` | n/a |
| export | json rfc8259 | `compose_export_json` (CMP `:125`) -> `serialize_bytes` (real) | CMP, wired | n/a |
| export zip leaf | `📤️export/.../🎒️zip/🔖️2.0/...` | `register() {}` | none | stub |
| import | json rfc8259 | leaf `📥️import/.../🔣️json/...` `deserialize`/`deserialize_bytes` is real, but the file has **no** `register` fn and no ComposerEntry row uses it | none | unregistered real converter |
| import | zip 2.0 | leaf `📥️import/.../🎒️zip/...` `register() {}` | none | stub |

---

## 3. Hub edges (natural hub check)

Natural hubs: drawing (draw, layout, shooting, note), image (raster, shooting), document (writer, note), presentation (animate), text (writer, note), table (forms), video (none in scope), animation (animate). Hub dialects are `s.stdio.semio@v1/<subset>` (`🗄️stdio/🗿️artifacts/🧿️semio/...`).

| artifact | natural hub | hub-in (hub -> artifact) | hub-out (artifact -> hub) | where the edge would be |
|---|---|---|---|---|
| draw | drawing | no | no | IO: none. CMP: none. Helpers `semio_drawing_snapshot` / `semio_drawing_node_from_plan_node` (`🖍️drawing/.../🚪️io/📤️export/🦀️.rs:89,112`) exist but are not registered |
| note | document / text / drawing | no | no | helpers only (`🗒️note/.../🚪️io/🦀️.rs:181`, schema `:664,690`) |
| writer | document / text | no | no | helpers only (schema `:699,707`) |
| animate | presentation / animation | no | no | helpers only (camera `:357,377`) |
| sequence | flow / table | no | no | helpers only (schema `:347,354`) |
| forms | table | no | no | helpers only (`💾️binary/📸️snapshot/🦀️.rs:400`) |
| sourcing | (none defined) | no | no | none found |
| layout | drawing / document | no | no | none (CMP only foreign exports) |
| raster | image | no (CMP hop exists on stdio side only) | no | IO: none. CMP: none. Helpers `🌉️semio-bridge` |
| shooting | drawing / image | no | no | helpers only (`📝️text/📸️snapshot/🦀️.rs:116,244`) |
| playbook | flow | no | no | helpers only (`🧬️mutations/🦀️.rs:197`) |
| home / space | none | no | no | none |
| playground | none | no | no | none |

Result: none of the 13 artifacts has an edge in the conversion graph to or from a semio hub.

---

## 4. Stubs and always-error leaves

| kind | location (under `P`) | note |
|---|---|---|
| Empty `register() {}` (33 leaves, CMP-only) | layout json import/export (2); raster 16 leaves (import png/jpg/tiff/gif/bmp/svg/json/dwg, export png/gif/json/bmp/jpg/tiff/svg); shooting json/txt import, json/txt export (4); playbook json/txt import, json/txt export (4); home json/zip/txt import, json/zip/txt export (6); playground zip import/export (2) | The graph never sees these |
| Layout dxf/svg/dwg import leaves (no `register`) | `📏️layout/.../📥️import/.../📐️dxf`, `🎨️svg`, `🏗️dwg` | analysis only, no `Deserializer` impl |
| Always-error sync serialize (IO, OWN) | draw: svg, pdf, png, dwg, dxf, txt serializers `serialize` = `owned_only_refusal` | real output only via owned factories; sync `io_run` always errors |
| Always-error editor handler | draw `import-svg` (`✏️editor/🎮️commands/📥️import-svg/🦀️.rs:15`): `Err("SVG import requires its retained admission job")`; the real path is `🧵️admission/🦀️.rs`, which calls the SvgIntoDraw document module directly (bypasses the graph) | - |
| Always-error editor handler | draw `import-image` (`📥️import-image/🦀️.rs:45`) `Err`; publish path decodes PNG/JPEG directly | bypass |
| Always-error editor handler | raster `import-png-file` (`📥️import-png/📄️file/🦀️.rs:25-27`) `Err("raster.import.requires-retained-work")` | end-to-end PNG import errors |
| Degenerate IO leaf | note `import/svg` (lossy raw-XML text dump) | registered, but no real svg parse |
| Unconfirmed | sourcing `import/zip` (IO): leaf header of sibling json claims zip is non-functional; body not fully read | - |
| Unregistered real converter | playground `import/json` (`deserialize`, `deserialize_bytes`) has no register fn and no entry | - |

---

## 5. Missing edges (summary per artifact)

| artifact | hub-in | hub-out | other missing edges |
|---|---|---|---|
| draw | no | no | png, pdf, dwg, dxf, txt imports; sync path for six exports only through owned jobs |
| note | no | no | none within foreign set; svg import is degenerate |
| writer | no | no | none within foreign set |
| animate | no | no | none within foreign set |
| sequence | no | no | none within foreign set |
| forms | no | no | csv import, xlsx import |
| sourcing | no | no | none within foreign set (zip import unconfirmed) |
| layout | no | no | all imports (json, dxf, svg, dwg, pdf, idml, step) absent from graph; all 8 exports CMP only |
| raster | no | no | all imports absent from graph; all 7 exports CMP only; PNG editor import always errors |
| shooting | no | no | all imports stubbed; txt export stubbed |
| playbook | no | no | everything (IoDeclaration empty; CMP not wired) |
| home (space) | no | no | everything (CMP wired, all leaves stubbed except via CMP composers) |
| space index | - | - | none |
| playground | no | no | json import not registered; zip import/export stubbed |

---

## 6. Unconfirmed items (not traced to completion)

- Shooting editor commands `import-snapshot-json`, `import-asset`, `import-asset-request`: handler modules not located.
- Raster `import-media` and sequence/sourcing/playbook `import_media` helpers: whether any runtime path reaches the decoders.
- Note `decode_png(` at artifact root line 46: reachability.
- Home `import-space` command: not traced.
- Sourcing zip import body: not fully read against the "non-functional stub" note.
- Forms dialect standard version: not read.
- Whether the `owned` export path for draw is used by the product export UI: not traced (only that the factories exist).
- Layout `analyze_source` callers (dxf/svg/dwg): not traced.
- Owned-path output of draw is not verified at runtime (no builds run).
