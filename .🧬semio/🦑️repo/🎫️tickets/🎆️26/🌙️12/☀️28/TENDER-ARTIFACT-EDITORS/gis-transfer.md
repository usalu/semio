# GIS transfer extraction

The GIS map editor already depended on a transfer package declared in the GIS artifact workspace. The package files were missing. The new package owns the existing format catalog, bounded import, export, clipboard and interchange command logic. It uses existing GIS codecs and feature operations. The editor remains the owner of the retained export job.

## Files added

Each path is relative to the GIS map editor's transfer directory at `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔁️transfer`.

- `📦️packages/🦀️rust/Cargo.toml` joins the existing GIS workspace.
- `📦️packages/🦀️rust/🦀️.rs` mounts the interchange API and its fixture tests.
- `🔄️exchange/🦀️.rs` contains the transfer implementation from the checked-in source, with imports redirected to existing GIS owners.
- `🧪️app/🦀️.rs` preserves the existing editor file-drop test at the separate path already referenced by the editor wrapper.

## Verification

Cargo metadata without dependencies passed for the GIS transfer package and Tender host. The subsequent Tender build reached its component package. GIS full-graph metadata using the native fallback reached a missing offline crates.io index entry for geojson. The managed repository metadata query waited under machine memory pressure. The GIS transfer package's tests were therefore not executed. No editor source or existing fixture was overwritten.
