# SQLite recovered-camera capture

`remodel_camera_pose` now carries nullable `capture_stream_id`, `capture_frame_index`, and `capture_asset_id` columns. The schema requires all three to be null or all three present, and bounds the frame index. Both the Rust and TypeScript SQLite projections preserve the typed optional `CameraCapture`; their readers reject partial tuples. Rust native semantic accounting includes the block fields and the row-width census was updated from 25 to 28. The SQL and TypeScript schema mirror match byte for byte.

A neutral fixture covers a present capture with maximum unsigned frame index and Unicode asset ID, a source-less camera, and three partial-tuple corruptions. New Rust and TypeScript laws exercise the authored round trip and independent SQLite rows. A direct Bun SQLite check successfully round-tripped both cases and independently rejected each partial tuple. Rust production files and the new law parsed with tree-sitter; the full pre-existing owned-test file has two unrelated tree-sitter errors at older async blocks. Scoped `repo limits` reported no overages. The native laws and TypeScript suite were not run on the shared host; the parent coordinates compilation. No Cargo manifests or lock files were changed.

## SQLite snapshot completeness

The TypeScript SQLite owner now projects and restores thumbnail binding maps, optional blob rows, reusable component assemblies, and exact binary64 occurrence transforms. Row forecasting includes these relationships, and restoration validates ordering, cardinality, ownership and complete scalar consumption through the existing reader. Empty bindings and absent assemblies return as `{}` and `null` respectively.

The independent SQLite law verifies both nonempty bindings and assembly records and round-trips the complete typed values. The exact/one-short budget law now uses an assembled fixture that actually populates all 52 tables; the default fixture explicitly expects the six optional tables to be empty. The full Bun SQLite suite passed after the changes: 29 passed, 0 failed. No native build was run. No generic JSON/DSL codec, Cargo manifest, or lock file was changed in this follow-up.
