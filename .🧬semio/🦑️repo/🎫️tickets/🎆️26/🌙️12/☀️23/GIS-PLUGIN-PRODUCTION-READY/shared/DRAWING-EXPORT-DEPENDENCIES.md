# Drawing export dependency declarations

The warm GIS Wasm check passed the ownership crate and found two undeclared imports in the shared drawing-to-DWG exporter. That exporter mutates polyline widths and face edge visibility on typed DWG objects. The two object model packages already existed in the Semio format workspace dependency table and in the resolved transitive graph.

Added both dependencies to the drawing export manifest and recorded the same direct dependencies in five existing lockfiles that lacked them. Parsed every affected lockfile and checked that both packages were already present and that the drawing exporter gained exactly the required edges. No package versions or exporter behavior changed. The warm locked Wasm check was restarted.

Affected lockfiles from the same write batch:
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock`
- `🌎️hub/Cargo.lock`

The later warm run found that `🌎️hub/Cargo.lock` had drifted. A concurrent update recorded DXF dependencies for the mesh import and export crates while dropping both drawing exporter edges. Reapplied the two edges to the latest file and verified the complete parsed lock remained identical apart from those additions.

Ran Cargo's workspace-only offline update against a generated copy using the `resolver.lockfile-path` setting. Cargo changed zero packages and left the copy byte-identical to the live Hub lockfile. The locked Wasm check was restarted. [Cargo update options](https://doc.rust-lang.org/cargo/commands/cargo-update.html#update-options).
