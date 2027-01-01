# Puzzle5D binary export budget

Binary inline lane admission now uses checked Base64 encoded size, not raw byte size. The exact 65,536-byte wire ceiling admits 49,152 raw bytes; 49,153 raw bytes selects segmented output. Overflow cannot select inline. Segmented output is bounded by the existing declared Puzzle command output budget and shared delivery. JSON behavior is unchanged.

The neutral `binary-export-boundary.json` fixture covers padding, zero length and values around the boundary. Python standard-library Base64 independently generated and checked both exact encoded strings and lane decisions for ten cases. The authored Rust unit test compares the first-party encoder and publication lanes against those values, and checks overflow; it was not run because the coordinator owns the queued native test and host capacity remains constrained.

Export now exposes `puzzle5d_export_result_publication`, `puzzle5d_export_is_assembly`, and `puzzle5d_export_paged_source_publication` for the retained worker. The typed snapshot source helper borrows complete slices, uses the same format mapping and binary publication, and does not by itself implement paged parsing or prove host range integration. An authored Rust unit tests format selection and failure filename; it was not run.

Changed paths under the Puzzle5D any subset: `✏️editor/🎮️commands/📤️export-snapshot/🦀️.rs`, `✏️editor/🧪️tests/🔬️unit/📤️import-export-and-menus/🦀️.rs`, and `✏️editor/🧪️tests/🔬️unit/📤️import-export-and-menus/🧫️fixtures/binary-export-boundary.json`.
