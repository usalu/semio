# 🚚️ Report: stdio format carrier edges (`formats`)

Status: **code written, not compiled, not tested.** The one test run I queued never built (memory and disk queue) and was cancelled by the coordinator. `rustfmt` parses the edited files; nothing beyond that is verified. All fidelities below are declarations that the listed tests still have to prove.

## Design

- `📇️registry/🧬️contract/🚚️carrier/🦀️.rs`: `CarrierCodec` trait, one constructor for both `IoEntry` rows, 256 MiB input bound, cancellation checkpoints, typed refusals, `bounded_nesting`, test laws (`carrier::laws`, feature `testing`), macro `carrier_io_entries!`.
- `serializer_entry`/`deserializer_entry` were not used: they require `ArtifactNativeSnapshot`, which no stdio snapshot except ifc/idf/idml implements. Payloads are the snapshot `ArtifactPack`, as `contract.md` demands.
- `🚚️carrier/🔍️identify/🦀️.rs`: one classifier per carrier, so a file has at most one answer. It already covers all 35 formats. It declines zip packages with `designmap.xml` (idml) and text that looks like idf.
- Registration: `register_io_entries` (assembly crate), called from each format's `assembly()`.
- Text formats are identified only from an `IoPayload::Text`; the host must hand UTF-8 files over as text. Imports of text formats also accept binary UTF-8.

## Edges (both directions)

| Format | Carrier | Dialect | Import | Export | Notes |
|---|---|---|---|---|---|
| svg | text | 1.1/* | Canonical | Exact | |
| png | binary | 1.2/* | Canonical | Exact | decoder caps allocation at 512 MiB |
| gltf `.gltf` | text | 2.0/* | Canonical | Semantic | external buffers diagnosed |
| gltf `.glb` | binary | 2.0/* | Canonical | Semantic | refuses a second binary-chunk buffer |
| stl ascii | text | ascii/* | Canonical | Exact | |
| stl binary | binary | ascii/* | Semantic | Lossy | diagnostics: precision, name length, attribute bytes, trailing bytes |
| obj | text | 3.0/* | Canonical | Exact | no end marker: a cut at a line boundary stays a valid shorter file |
| step | text | ap214/* | Semantic | Exact | comments diagnosed; nesting bound 256 |
| dxf | text | r12/* | Semantic | Exact | requires `EOF` and closed sections; non-R12 sections diagnosed |
| pdf 1.4 | binary | 1.4/* | Lossy | Semantic | page size and text only, diagnosed; requires `%%EOF` |
| pdf 1.7 | binary | 1.7/* | Semantic | Exact | requires `%%EOF` |
| ifc 4, 4x3, 2x3 | text | 4, 4x3, 2x3 /* | Semantic | Exact | comments diagnosed; nesting bound 256 |
| json | text | rfc8259/* | Canonical | Exact | nesting bound 256 |

Subset dialects (svg tiny/basic, pdf profiles, step cc1 to cc6, ifc MVDs, gltf and obj views) have no carrier rows of their own.

## Defects fixed on the way

- stl binary: allocated from the unchecked facet count (hostile file could abort). stl ascii: accepted files cut before `endsolid`.
- glb: accepted truncated containers (declared length ignored).
- IFC `GlbIntoIfcNative` claimed every GLB file in identification; its `sniff` override is removed (the route stays).

## Tests to run

```
repo test-rust semio_s_artifact_stdio_contract::carrier::identify_tests::every_sample_file_is_identified_as_itself_only semio_s_artifact_stdio_contract::carrier::identify_tests::truncated_and_random_inputs_are_answered_without_panicking semio_s_artifact_stdio_contract::carrier::identify_tests::an_archive_without_a_readable_directory_is_low_confidence_zip
repo test-rust semio_s_artifact_stdio_svg::carrier_laws::a_real_svg_file_travels_through_both_carrier_edges
repo test-rust semio_s_artifact_stdio_png::carrier_laws::a_real_png_file_travels_through_both_carrier_edges
repo test-rust semio_s_artifact_stdio_gltf::carrier_laws::a_real_gltf_file_travels_through_both_carrier_edges semio_s_artifact_stdio_gltf::carrier_laws::a_real_glb_file_travels_through_both_carrier_edges
repo test-rust semio_s_artifact_stdio_stl::carrier_laws::a_real_ascii_stl_file_travels_through_both_carrier_edges semio_s_artifact_stdio_stl::carrier_laws::a_binary_stl_file_travels_through_both_carrier_edges
repo test-rust semio_s_artifact_stdio_obj::carrier_laws::a_real_obj_file_travels_through_both_carrier_edges semio_s_artifact_stdio_obj::carrier_laws::a_face_naming_a_missing_vertex_is_refused
repo test-rust semio_s_artifact_stdio_step::carrier_laws::a_real_step_file_travels_through_both_carrier_edges semio_s_artifact_stdio_step::carrier_laws::hostile_nesting_is_refused
repo test-rust semio_s_artifact_stdio_dxf::carrier_laws::a_real_dxf_file_travels_through_both_carrier_edges
repo test-rust semio_s_artifact_stdio_pdf::carrier_laws::a_real_pdf_1_4_file_travels_through_both_carrier_edges semio_s_artifact_stdio_pdf::carrier_laws::a_real_pdf_1_7_file_travels_through_both_carrier_edges
repo test-rust semio_s_artifact_stdio_ifc_catalog::carrier_laws::real_ifc_files_of_three_schemas_travel_through_their_carrier_edges semio_s_artifact_stdio_ifc_catalog::carrier_laws::the_exchange_rows_include_the_bim_and_fem_domains
repo test-rust semio_s_artifact_stdio_json::carrier_laws::a_real_json_file_travels_through_both_carrier_edges semio_s_artifact_stdio_json::carrier_laws::hostile_nesting_is_refused
```

The existing tests of stl, gltf and ifc 4x3 should be run too, because of the three decoder and sniff changes. Cargo.lock files will pick up one new contract dependency (`semio-framework-artifact-reference`) and dev-dependencies `roxmltree` (svg) and `lopdf` (pdf).

## Findings

- **IFC BIM and FEM rows are registered** (audit was wrong): `native_exchange` of ifc 4x3 re-exports the FEM crate's `io_entries`, which includes `domains::io_entries`. One test above asserts it.
- **DWG**: the codec reads AC1018, AC1021, AC1024, AC1027 and AC1032 (full document only for AC1024, drawing projection otherwise) and writes content only as AC1024; an AC1018 stamp survives only on a preamble-only document. Both `.dwg` sample files under the ac1018 standard are AC1024. Decision: `ac1018` should remain an import-only dialect and nothing should export to it. Not implemented; `draw` and `note`, which target `ac1018`, need to move to `ac1024`.
- The demo assets `gif 87a .../🖼️.gif` and `pptx .../📽️.pptx` are empty files.

## Open

- **No carrier edges**: avi, bcf, binary, bmp, csv, deflate, docx, dwg, epw, gif, html, jpg, las, md, mp3, mp4, ply, pptx, tiff, tsv, txt, wav, xlsx, xml, zip. idf, inventory, idml belong to `codecs`.
- **Composer rows not dropped.** Remaining readers: `io_dispatch`/`io_compose_via`, the plugin host router (`register_plugin` routes), the workflow media fallback and `describe`.
- IFC 4x3 still also has its two `s.stdio.txt` `IoEntry` rows next to the new text carrier rows.
- TypeScript mirror, parity fixtures and committed descriptors not updated.
- `📜️artifact-definition.json` statuses not corrected.
- No third-party reader for the identification table, dxf, stl, obj, step and ifc beyond small independent readers in the tests.
- Decompression bombs (png aside: pdf filters, glb data URIs) not audited.
