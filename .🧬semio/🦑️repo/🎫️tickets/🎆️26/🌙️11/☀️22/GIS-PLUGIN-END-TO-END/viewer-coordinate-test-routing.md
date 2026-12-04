# Viewer coordinate law routing — 2026-12-04

The Viewer Map tests existed but their production module did not include them. The real owner is semio-s-artifact-gis-gismap-windows; the top-level artifact reexports that crate rather than compiling a second copy of this module. The map module now registers its existing unit test file once with cfg(test).

The previous test used the top-level artifact-only default_document and MapFeature. The window crate instead uses its existing snapshot dependency, GisMapSnapshot::default() and its exported MapFeature. The old default_document parses the Demo and is not equivalent to an empty snapshot; the tested contract needs only the camera and the explicitly inserted unique feature, neither of which depends on unrelated Demo positions. The fixture fixes the same id, label and coordinates, with the existing GeoJSON development dependency supplying an independent point-coordinate encoding oracle.

repo test-file --dry-run --json on the Viewer Map test file now selects cargo-test, crate semio-s-artifact-gis-gismap-windows, lib target, and the window crate Cargo.toml. The matching managed proof is repo test-file --remote-only followed by ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🧪️tests/🔬️unit/🦀️.rs. This is route verification only; no native compilation was run locally.
