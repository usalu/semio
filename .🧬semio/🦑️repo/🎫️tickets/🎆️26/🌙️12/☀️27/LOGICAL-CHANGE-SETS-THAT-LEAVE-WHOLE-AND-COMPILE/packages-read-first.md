# Packages read before the compiler

Read on 29 December 2026 while another session was still changing the stages (nest, remodel, sourcing and note grew during the reading). Rerun the two tools before compiling. The per-name records are in `reading.json` in each stage.

## Nest (m01)

Ready for the compiler once m01-bring-framework-stage is in. No held file is needed; the held spatial unit test (m20 differs) stays out, so the live test may not match the new nester (not checked).

| Name or path | Verdict | Why | Needs |
|---|---|---|---|
| camera_json | false alarm | The dev tests use a local variable and a struct field of the same name; none imports the removed nest function. |  |
| 🪺️nest/🧊️3d/…/🧬️schema/📸️snapshot/🟦️ | false alarm | TypeScript import without extension; 📸️snapshot/🟦️.ts is in the package. |  |
| 🪺️nest/🧊️3d/…/🧬️schema/🔺️diff/🟦️ | false alarm | TypeScript import without extension; 🔺️diff/🟦️.ts is in the package. |  |
| ToolRunFinalization | neighbour | Found beside the tools: both nest tool definitions use it; live has no such type. | m01-bring-framework-stage (⏯️tool-run/📐️definition/🦀️.rs) |

## Remodel (m01)

Ready with four held files of this stage, after m01 framework, os-plugin and os-rest.

| Name or path | Verdict | Why | Needs |
|---|---|---|---|
| EARLY_INTERACTIVE_REGISTRATION_INLIER_SHARE | neighbour | Live seed-and-registration still reads it; the held text is the other half of the registration rework (it uses the new constants and picture_cell). It is held for clashing lines, so it must be merged with live's newer changes by hand. | held.json: 📸️remodel/📸️remodeling/…/✏️editor/⚙️engine/📸️sfm/🧭️seed-and-registration/🦀️.rs |
| 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🧫️archive-frontier.json | neighbour | Fixture read by the binary mutations test. | m01-bring-os-plugin-stage |
| 📸️remodel/📸️remodeling/…/✏️editor/⚙️engine/🏭️reconstruction/📦️packages/🦀️rust/Cargo.toml | neighbour | Found beside the tools: the package's reconstruction source uses the new capture crate; only the held Cargo.toml adds that dependency (one line). | held.json of this stage |
| 📸️remodel/📸️remodeling/…/✏️editor/🫧️transient/🦀️.rs | neighbour | Found beside the tools: the package's export panel reads export_unit, export_up and export_texture, which only the held text defines. Held as written before live's version, so merge by hand. | held.json of this stage |
| 📸️remodel/📸️remodeling/…/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml | neighbour | Found beside the tools: the package's mutations test uses semio-os-history-codec, which only the held Cargo.toml adds (with pack). | held.json of this stage |
| ToolRunSurface, ToolRunFinalization | neighbour | Found beside the tools: used by the reconstruction run contract. | m01-bring-framework-stage |
| offload_capacity, offload_submit, offload_poll | neighbour | Found beside the tools: used by the run job through semio_plugin_abi::pure. | m01-bring-os-plugin-stage (🔌️plugin/🧬️schema/🎛️pure/🦀️.rs) |
| BorrowedProjectedOperation | neighbour | Found beside the tools: used by the binary mutations test. | m01-bring-os-rest-stage (📜️history/⚙️codec) |

## Sourcing (m06)

Blocked by TableDrawingPath, scene_payload_capacity and curated_rows_in. It also needs m06 framework, os-rest, plugins-rest and three held files.

| Name or path | Verdict | Why | Needs |
|---|---|---|---|
| view_model | neighbour | The TypeScript hit is a comment. The live pool unit test, mounted by the package's ⚙️operations/🧪️tests/👁️viewer-windows, still calls view_model; the held text of that test does not. m08 has a different text of it. | held.json: 🪵️sourcing/🗂️curation/…/👁️viewer/🎭️modes/👁️view/🪟️windows/🏊️pool/🧪️tests/🔬️unit/🦀️.rs |
| SOURCING_CURATION_WINDOW_PREVIEW | false alarm | The package's preview window still exports it, as a `pub use … as` re-export the tool does not read. |  |
| SOURCING_CURATION_BODY_PREVIEW | false alarm | Same re-export. |  |
| 🧰️framework/🔨️modules/🌳️typology/📦️packages/🦀️rust | neighbour | Path dependency of ten package crates. | m06-bring-framework-stage |
| 🧰️framework/🔨️modules/🧩️contribution-store/📦️packages/🦀️rust | neighbour | Path dependency of the domain runtime crate. | m06-bring-framework-stage |
| 🧰️framework/🔨️modules/🌳️typology/🧪️tests/🧫️fixtures/🔣️hollow-core.json | neighbour | Fixture of two contributed-definition tests. | m06-bring-framework-stage |
| 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/🧬️schema/🔣️.json | neighbour | Schema read by the attachment unit test. | m06-bring-os-rest-stage |
| ✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/🚀️entry/♻️lifecycle/🟦️.ts | neighbour | Imported by the two dev-route tests. | m06-bring-plugins-rest-stage |
| 🪵️sourcing/🗂️curation/…/🧬️schema/🧾️domain/📦️packages/🦀️rust/Cargo.toml | neighbour | Found beside the tools: the package's domain sources use typology, contribution-store, hash and the value testing crates, which only the held Cargo.toml adds. | held.json of this stage |
| 🪵️sourcing/🗂️curation/📦️packages/🦀️rust/Cargo.toml | neighbour | Found beside the tools: the package's artifact root uses semio_s_artifact_sourcing_curation_scene, which only the held Cargo.toml adds. Held for clashing lines. | held.json of this stage |
| TableDrawingPath | blocked | Found beside the tools: the picture sources import semio_plugin::TableDrawingPath (framework TableCell::Drawing, described in ticket SOURCING-TYPOLOGY-PRODUCTION/thumbnails-dec24.md). No definition in live's plugin or UI crates, in any stage or unpublished tree, or in the journal versions of table files read. | not found |
| scene_payload_capacity | blocked | Found beside the tools: 🧊️rich.rs calls semio_plugin::scene_payload_capacity. It exists only in a set-aside text of the plugin window file (origin g1-m16), not in live or a stage. | ~/.local/share/semio/unsealed-2026-12-29/texts/01c53aa718bbf309433ef5304651bc58fff8a94a67d78819debded7a79b4108d (🔌️plugin/🪟️window/🦀️.rs) |
| curated_rows_in | blocked | Found beside the tools: the export-curated-csv command imports it from the editor's curated window; neither the package's nor live's curated window defines it, and no stage or unpublished tree does. | not found |

## Note (m12)

Blocked by the CJK font. It also needs m12 framework (with the held intrinsic-size) and stdio, and the held Cargo.toml, mirrors, note root, schema and svg files of this stage.

| Name or path | Verdict | Why | Needs |
|---|---|---|---|
| navigator_engagement_input | neighbour | Live note/🦀️.rs and the Rust mirror still mount it; the held texts do not. The old folder is in deletes.json. | held.json: 🗒️note/🗒️note/🦀️.rs and the two 🪞️mirror/🦀️.rs |
| semio_hubs | neighbour | The package's 🚪️io/🦀️.rs drops the module; the live svg import and export still use it, the held texts do not. Then live 🗒️note/🗒️note/…/🚪️io/🧿️semio-hubs/🦀️.rs is dead and should go; it is no longer listed in deletes.json. | held.json: the svg 1.1 serializer and deserializer 🦀️.rs |
| note_document_bounds | deletion | Only the old semio-hubs file uses it (the other hit is a doc comment in the package). | 🗒️note/🗒️note/…/🚪️io/🧿️semio-hubs/🦀️.rs should be deleted; not in deletes.json |
| 🗄️stdio/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔤️fonts/✒️cff/📦️packages/🦀️rust | neighbour | Path dependency of the render crate. | m12-bring-plugin-stdio-stage |
| 🗄️stdio/📖️pdf/🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/🚪️io/🔄️codec/📦️packages/🦀️rust | neighbour | Workspace dependency of the interop crate. | m12-bring-plugin-stdio-stage |
| NotoSansCJKsc-Subset.otf | blocked | Found beside the tools: the stdio stage's pdf font embedding include_bytes!s 🌏️fallback/NotoSansCJKsc-Subset.otf, which the note PDF renderer depends on. Not in live, any m12 stage, held list or unpublished tree; per the task it exists only on m12. | the file from m12 |
| 🗒️note/🗒️note/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml | neighbour | Found beside the tools: the package's new crates (interop, render, content, widgets) are only wired in by this held Cargo.toml and the two held 🪞️mirror/🦀️.rs. Held as older than live's / clashing, so merge by hand. | held.json of this stage |
| is_note_document_schema | neighbour | Found beside the tools: imported by five package files; only the held schema text defines it. | held.json: 🗒️note/🗒️note/…/🧬️schema/🦀️.rs |
| displayed_raster_dimensions | neighbour | Found beside the tools: used by the image widget; live lacks it. | held.json of m12-bring-framework-stage: 🧰️framework/🔨️modules/📏️intrinsic-size/🦀️.rs (merges cleanly) |
| NaturalPagedAdmission, NaturalJson*, PngStream, with_decode_recovery | neighbour | Found beside the tools. | m12-bring-framework-stage |
| decode_first_page, embed_subset, written_document, rasterize_band, drawing_raster_size, PaidBand* | neighbour | Found beside the tools. | m12-bring-plugin-stdio-stage |

## Layout (m17)

Ready with held files of this stage (pdf encoding, retained job, image picker for tests), after m17 os-renderer.

| Name or path | Verdict | Why | Needs |
|---|---|---|---|
| release | neighbour | Most of the 109 hits are other release methods. The live retained job calls image.release(), which the package's original-image replaces with reject/retired_rejection; the held text uses the new methods. | held.json: 📏️layout/📏️layout/…/✏️editor/📤️export-tool-job/🧵️retained/🦀️.rs (m12 has a different text) |
| mutations_codec | false alarm | The snapshot text codec has its own private module of that name. |  |
| PDF_UNICODE_PREFIX | neighbour | Live pdf encoding still reads it; the held text uses the new unicode items. | held.json: 📏️layout/📏️layout/…/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🦀️.rs (clashing lines, merge by hand) |
| unicode_range | neighbour | Same file. | held.json: 📏️layout/📏️layout/…/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🦀️.rs (clashing lines, merge by hand) |
| PDF_ENCODING_CMAP | neighbour | Same file. | held.json: 📏️layout/📏️layout/…/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🦀️.rs (clashing lines, merge by hand) |
| 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖼️original-cap/original-picture.json | neighbour | Fixture of the scene cards test. | m17-bring-os-renderer-stage |
| plane_length | neighbour | Found beside the tools: the package's faithful-primitives calls it; only the held encoding text defines it. | held.json: 📏️layout/📏️layout/…/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🦀️.rs (clashing lines, merge by hand) |
| report_to_windows | neighbour | Found beside the tools: the package's retained tests call it. | held.json: 📏️layout/📏️layout/…/✏️editor/📤️export-tool-job/🧵️retained/🦀️.rs (m12 has a different text) |
| destination_fixture_pages | neighbour | Found beside the tools: a test in the package's committed-image calls it. | held.json: 📏️layout/📏️layout/…/✏️editor/📂️image-picker/🦀️.rs (clashing lines) |

## Order

On each machine: framework first, then os (os-plugin, os-rest, os-renderer as named above), then stdio (note only) and plugins-rest (sourcing only), then the plugin. No mend of a live file outside a package was found.

## Limits of this reading

Besides the two tools, I checked path and workspace dependencies of every Cargo.toml in each package, the new names imported from other crates, and what held files define that the package uses. All dependencies not named above exist in live or in the package. Changed method signatures, fields and visibility cannot be seen by reading names; only the compiler will show them. I did not check whether older live folders that a package no longer mounts (for example sourcing's old extensions) should be deleted.
