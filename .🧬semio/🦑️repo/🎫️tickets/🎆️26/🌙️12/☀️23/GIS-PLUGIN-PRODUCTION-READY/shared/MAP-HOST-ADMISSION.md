# Map host source admission

The root host-test closure measured 4,014 active lines before this change. The existing tile-coordinates crate now owns the tile-coordinate module, including its unchanged portable JSON corpus and third-party `geo` oracle test. The map root reexports the same `tile_coordinates` module, and the existing `tile_coordinates::gis_policy` path is preserved. No dependency or lock changes were needed.

`repo limits` now measures the root host-test closure at 3,922 active lines and 248,253 bytes, below its 4,000-line and 262,144-byte limits. The tile-coordinates crate has no source-limit finding. The command still reports the two pre-existing DWG lock dependency findings described in `MAP-CRATE-SPLIT.md`; those are being handled separately.

The fixture and oracle test moved with their implementation and have not been executed: the local compiler capacity queue is saturated. The existing GIS release validation should include the tile-coordinates crate test to execute the moved test.
