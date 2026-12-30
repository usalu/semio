# Grid2D 64ae direct dependencies

The held 64ae Cargo diagnostics identify 14 unresolved raster references in the Grid2D editor and one unresolved PNG import in tile-image. The v1 manifest lacked direct dependencies for both already-authored owners. Added the exact path dependencies for semio-s-artifact-wfc-grid2d-raster and semio-s-artifact-stdio-png, preserving the existing calls.

The guarded manifest edit started from SHA-256 30e931435787ec71ad868783963acf10e9279e961c7380822e7dc3431cabfdfb and produced 1f4c1588b969b8f675115b7a980b8fdea6fc1424d5408fde0dff27a559dd78c2. Python tomllib resolved each path and confirmed its package name (run 20261229T232212378Z-8704-upr072). Cargo metadata --no-deps --locked passed for the Grid2D workspace (run 20261229T232204919Z-8500-4cnihn). These checks do not compile the crate or establish a fully refreshed Hub lock. No compiler was run.
