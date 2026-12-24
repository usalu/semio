# generation2d import/export cells

State on 2026-12-23 22:1x: code and tests written, **nothing compiled or run yet**. No cell is done until the commands below pass.

Paths are relative to `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`. Tests are in `🧪️tests/🕸️format-mesh` (fixture `🔣️.json`).

| Cell | State | Leaf | Test | Oracle |
|---|---|---|---|---|
| import svg | written, not run | `📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any` | `third_party_inputs_import_as_graph_sources`, `drawing-import` | resvg |
| import dxf | written, not run | `…/📐️dxf/🔖️r12/✳️any` | `third_party_inputs_import_as_graph_sources` | IxMilia `dxf` writes input |
| import dwg | written, not run | `…/🖊️dwg/🔖️ac1018/✳️any` | same | `acadrust` writes input |
| import pdf | written, not run (text only, diagnostic) | `…/📖️pdf/🔖️1.4/✳️any` | same | `lopdf` writes input |
| import json | written, not run | `…/🔣️json/🔖️rfc8259/✳️any` | `the_document_carriers_round_trip_and_serde_json_reads_the_json` | `serde_json` |
| import txt | written, not run | `…/🔤️txt/🔖️utf-8/✳️any` | same | none exists for the native DSL; round trip only |
| export svg | written, not run | `📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any` | `resvg_reads_the_svg_export_and_its_import_reads_it_back` | resvg |
| export png | written, not run | `…/📷️png/🔖️1.2/✳️any` | `tiny_skia_reads_the_png_export` | tiny-skia |
| export dxf | written, not run | `…/📐️dxf/🔖️r12/✳️any` | `ixmilia_dxf_reads_the_dxf_export_and_its_import_reads_it_back` | IxMilia `dxf` |
| export dwg | written, not run | `…/🖊️dwg/🔖️ac1018/✳️any` | `acadrust_reads_the_dwg_export_and_its_import_reads_it_back` | `acadrust` |
| export pdf | written, not run | `…/📖️pdf/🔖️1.4/✳️any` | `lopdf_reads_the_pdf_export_and_its_import_reads_its_text_back` | `lopdf` |
| export json | written, not run | `…/🔣️json/🔖️rfc8259/✳️any` | `the_document_carriers_round_trip_…` | `serde_json` |
| export txt | written, not run | `…/🔤️txt/🔖️utf-8/✳️any` | same | none; round trip only |

Editor reachability: `importDrawing` picker accepts `.svg,.dxf,.dwg,.pdf,.json,.txt`; `exportDocument` offers all seven formats with English and German labels. Test: `a_picked_file_is_imported_and_the_document_is_downloaded_as_json` (editor lib).

## Done in code
- Shared writer `📤️export/✍️writer`; each leaf owns its writer or encoder and row; `🗂️formats` only lists rows.
- Kinds constants in `🧬️schema`; `dwg` and `pdf` composer capabilities; separate pdf crate removed (mounted in the io crate), dev composition updated.
- Existing tests and contract fixtures updated for the new rows.

## Remaining
1. Coordinator refreshes locks: `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d`, `✏️s/🧑‍💻dev/🧩️composition`.
2. Compile and run, then fix (commands, from the generation2d workspace):
   `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test -p <crate>` for `semio-s-artifact-procedural-2d-io`, `semio-s-artifact-procedural-2d-editor --lib`, `semio-s-artifact-procedural-generation2d --lib`, `semio-s-artifact-procedural-2d-svg-publication`, `semio-s-artifact-procedural-2d-model --lib`.
3. `bun test` for `✏️editor/📤️svg-file/👣️steps/🧪️tests/🟦️.test.ts` (fixture schema changed).
4. Fill in results here.

Unverified assumptions to check at compile time: framework and stdio `Noticed` types are the same; `input.snapshot` passes as `&Generation2dSnapshot` to the document writers; `acadrust`, `lopdf`, `dxf` API calls in the new test.
