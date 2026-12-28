# GIS map editor source boundary

The authored default source boundary is 262,144 physical bytes and 4,000 active lines per compile unit. Before the extraction the map editor test closure measured 295,845 bytes and 4,484 active lines.

The reusable map file and clipboard exchange implementation now belongs to the `semio-s-artifact-gis-gismap-gis2d-transfer` package; the editor retains its app-specific export worker and reexports the exchange surface. Existing language-neutral exchange tests and their unchanged fixture remain mounted with the extracted implementation. The editor-specific file-drop test remains in the editor.

`SEMIO_LANGUAGE=en repo limits` on the map editor package reports zero over-limit units: its test closure is 253,472 bytes and 3,811 active lines, respectively 97% and 95% of the limits. The same check on the new transfer package reports nothing near or over its boundaries. No boundary was increased.

The map workspace and Hub lockfiles were updated to include the new package and its editor edge. A TOML comparison confirmed both lock entries matched its manifest dependencies before the subsequent addition of the manifest-derived `semio-framework-pack-json` edge to both locks. The map and Hub locks are shared with concurrent work.

A coordinated locked compilation and execution of the extracted fixture tests are still required; their results were not available when this note was written.

The four new absolute source paths measure 171, 167, 159 and 154 UTF-16 code units (package manifest, package Rust root, exchange implementation, and editor app test, respectively), each below 256 on this machine. TOML inspection confirms that the transfer package path is an explicit member of the gismap workspace and that the editor's dependency path resolves to its manifest. It is not a direct Hub workspace member; Hub consumes the gismap graph through its existing path dependencies, and its lock includes the transfer dependency. Cargo discovery is subject to the pending locked compile.
