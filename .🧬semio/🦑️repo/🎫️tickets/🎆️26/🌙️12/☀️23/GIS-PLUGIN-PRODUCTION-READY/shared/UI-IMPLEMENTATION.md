# GIS panel implementation

- Map inspector exposes eligible scalar attributes through the framework tree window at gis2d-play-inspector.properties. The host supplies view requests. Rows retain edit and removal bindings; the fixed 16-row cap is removed. Values remain borrowed until display except scalar admission checks. The shared window clamps offsets to the last available window when selection changes.
- Map artifact rows show nonempty labels with the raw ID as description; raw IDs remain keys and unnamed or oversized labels fall back to IDs.
- Terrain data feature lists use window sections with full eligible extents and original-index keys.
- Added Rust projection regressions for later attributes and their actions, named/unnamed features, and later terrain features.

## Verification

repo test-file for the map panel suite exceeded the 300-second RPC timeout. Terrain repo test-file failed before Cargo admission with “Cargo test-file source identity changed before admission” after 232 seconds. Neither result verifies compilation or behavior. Blocker g1-m07-799 reports this. A focused repo test-rust attempt was started afterward. Mounted UI, keyboard/screen-reader behavior, cross-platform behavior, and third-party/language-agnostic comparison remain unverified.

The correct focused map route is semio-s-artifact-gis-gismap-gis2d-unit-tests::panels, with artifact::named_features_display_labels_with_ids and inspection::later_attributes_remain_editable_and_removable. The focused terrain route is semio-s-artifact-gis-gisterrain-editor::editor::gis3d::panels::terrain_data::tests::later_imported_features_are_available_through_the_window. Focused repo test-rust calls are pending.

The focused terrain repo test-rust call also timed out at the 300-second RPC deadline without a result.
The correct focused map repo test-rust call likewise timed out at the 300-second RPC deadline without a result.
