# 🖼️ Report: hubs-media (paused 2026-12-23)

Paths below are under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/`.

## Done: pure hub conversions (no `IoEntry` rows yet)

| Edge | Function | Crate | Intended fidelity | Stated loss |
|---|---|---|---|---|
| drawing -> image | `drawing_to_image` | drawing-export | Lossy | rasterised at 1 px per canvas unit, longest edge capped at 4096 |
| image -> drawing | `image_to_drawing` | drawing-import | Lossy | first frame only, ICC and metadata dropped |
| drawing -> document | `drawing_to_document` | drawing-export | Lossy | rasterised figure |
| image -> document | `image_to_document` | image-export | Lossy | as image -> drawing |
| document -> drawing | `document_to_drawing` | drawing-import | Lossy | A4 pages, estimated wrap, styles and links dropped |
| presentation -> drawing | `presentation_to_drawing` | drawing-import | Lossy | one page per slide; placeholders, notes, masters dropped |
| graph -> drawing | `graph_to_drawing` | drawing-import | Lossy | kinds, ports, properties, edge direction not drawn |
| graph -> flow | `graph_to_flow` | flow-import | Lossy | sizes, ports, edge labels and properties dropped |
| flow -> graph | `flow_to_graph` | flow-export | Exact (to be proven) | none |
| graph -> table | `graph_to_table` | graph | Exact (to be proven) | none |
| table -> graph | `table_to_graph` | graph | Lossy for foreign tables | edge list or one node per row, with notices |
| graph <-> json | `graph_to_json`, `json_to_graph` | graph | Exact (to be proven) | none |
| image -> video | `image_to_video` | image-export | Lossy | one png key frame per image frame |
| video -> image | `video_to_image` | image-import | Lossy | sample 0 of the first video stream; png, rgba, jpeg only |

Manifest edits: new dependencies in the drawing, image, flow and graph package manifests; one workspace dependency row `semio-s-artifact-stdio-semio-graph-snapshot` in the semio `Cargo.toml`; `Cargo.lock` was updated by cargo.

## Tests: written, NOT RUN

`🧪️tests/🌉️hub-conversions/🦀️.rs` in drawing export (pixel comparison against resvg), drawing import, image export, flow export and graph io (serde_json reads the JSON).
The one attempt, `repo test-rust --language=en semio_s_artifact_stdio_semio_image_export::hub_conversion_tests`, first failed on a wrong manifest path (fixed), then waited for a build lane and capacity and was cancelled without compiling.

## Compile state

**Not verified: none of the new code has been compiled.** `repo cargo --language=en --store=shared --configuration=prototype -- check --manifest-path <semio Cargo.toml> --lib --tests -p semio-s-artifact-stdio-semio-{graph,flow-import,flow-export,image-import,image-export,drawing-import,drawing-export}` waited about 20 minutes for capacity and was cancelled before it started.
`repo limits` on the drawing, image, flow and graph folders reported 0 over limit (`drawing-import` and `graph-examples` are near the line limit). The paths and types were checked by reading; that found and fixed one wrong path (video types live in `semio-s-artifact-stdio-semio-video-model`).
Because the tree is shared, run that check first on resuming; a failure would be in the files listed under `🌉️hub-conversions`, `🧿️semio/🔖️v1/`, `🧾️json/🔖️rfc8259/` or in the manifests.

## Next

1. Run the compile check above, then the five hub test filters, one at a time.
2. When `hub-pattern.md` exists: typed leaves and `IoEntry` rows, starting with drawing -> image and image -> drawing. `semio_io_conversion!`, `serializer_io_entry_of` and `deserializer_io_entry_of` already exist in live code.
3. Migrate the import and export leaves of drawing (including the pdf crates), image, video, audio and flow from composer rows; register the drawing DWG leaves; set fidelity per tested edge.
4. Graph has no `CONVERSION`: add it and list it in `🧩️composition` (and `🔗️conversions/🔣️.json` if the check requires).
5. Language-agnostic fixtures for the hub conversions (tests currently build their inputs in Rust); TypeScript mirrors and parity fixtures.
6. Remove replaced composer rows. `raster` calls `CONVERSION.register` of image and drawing import/export, which keeps working with the macro.

Not started: audio (no hub edge was requested), fidelity declarations, registration of anything.
