# Raster JSON Rust audit

The format bridge manifest is `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml`, package `semio-s-artifact-raster-raster-io-formats`. The editor manifest is `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`, package `semio-s-artifact-raster-raster-editor`.

Exact test-rust selectors from the live module declarations:

- `semio_s_artifact_raster_raster_io_formats::tests::json_carries_exact_owned_image_and_rejects_missing_or_invalid_content`
- `semio_s_artifact_raster_raster_io_formats::mesh_tests::json_cells_keep_the_pixels_and_serde_json_reads_them`
- `semio_s_artifact_raster_raster_editor::media_export::original_work::json_limit_tests::json_export_uses_the_import_file_limit`
- `semio_s_artifact_raster_raster_editor::media_export::authority_tests::source_authority_preserves_fault_and_refuses_foreign_publication` tests authority, not JSON fault delivery. No dedicated Rust test of the JSON fault staging was found.

The mesh test decoded embedded bytes as PNG after the serializer switched to the image Pack carrier; it now decodes that carrier and checks dimensions and exact samples. JSON export work previously called the unbounded serializer; it now calls the bounded serializer and routes early refusal to the existing size fault, retaining the final full-file limit check. The bounded serializer still constructs each individual Pack before checking its encoded length and runs synchronously; it is not a streaming or cancellation guarantee. The importer enforces matching unique asset rows and decodes each before assigning its image child; this narrow static audit found no additional definite compile or data correctness defect.

No build or tests were run. These edits and selectors require coordinated native validation.
