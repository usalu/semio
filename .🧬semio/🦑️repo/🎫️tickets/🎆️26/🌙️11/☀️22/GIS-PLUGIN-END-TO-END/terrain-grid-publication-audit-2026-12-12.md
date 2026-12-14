# Terrain Grid Publication Audit

The producer serializes the shared `TerrainElevationGrid` type inside `elevationGrid`, and the surface WASM session decodes the same type. The grid's fields are `bounds`, `rowsMillimetres`, and optional `missingSamples` in camelCase. No source-level producer/consumer schema incompatibility was found.

The session rejects invalid WGS84 bounds, nonrectangular grids, dimensions outside 2–65, and invalid missing-sample masks. Grid mesh creation also requires valid origin and exaggeration; a topology without faces produces an empty mesh. An accepted grid has one visible tile independent of camera. The React layer initializes asynchronously, silently returns if the grid is rejected, computes visible rows only when session and camera are ready, and renders only published geometry. Feature labels come from a separate overlay path and a colorful guide-grid frame does not demonstrate terrain mesh. The physical pre-click and post-timeout frames show no visible mesh; the source does not identify which step failed.

A bounded browser-only diagnostic could instrument the actual served WorldTerrainLayer module response, logging only grid presence, row/column counts and bounds validity, grid acceptance, visible tile count, mesh vertex/index counts and mounted geometry count. It must verify the exact source transformation and omit grid contents and URLs. This would separate decode/admission, visibility, mesh and mounting without a production hook. No browser or production edit was made.

## Opt-in browser diagnosis

The smoke verifier accepts `--diagnose-renderer`. It intercepts only the same-origin WorldTerrainLayer module and instruments five exact unique source anchors or serves the original response unmodified if any anchor fails. The output reports match status, bounded grid dimensions and validity flags, grid admission, visible tile count, mesh vertex/index counts and post-commit geometry count. It emits no elevation samples. The diagnostic is separate from the unchanged acceptance verdict.

Two focused tests passed for route scope, complete-or-none source transformation and syntactic form. A read of the warm server's served Vite module matched all anchors; this was not a browser run and does not establish that the actual page requested that module. The smoke verifier passed syntax checking.

## Served Surface WASM discrimination

The real opt-in trace matched the served layer and observed a rectangular 33×33 grid with valid bounds and no string mask, followed by `set_elevation_grid_json` returning false and zero committed geometries. The served Surface WASM package owner receipt names its owner and files but has no source digest.

A no-browser execution loaded the exact served `c31d3002bfa916304f57c297` package's own JavaScript glue and WASM. A valid synthetic 33×33 grid was rejected. With origin and exaggeration set from the existing rectangular-elevation-grid fixture, that exact fixture's grid was also rejected. Current native source and the managed produced-package browser suite both explicitly expect acceptance of that same fixture. This proves a behavioral discrepancy between the served package and the expected source contract; it does not alone distinguish stale provenance from a target-specific or source-test defect. The package is owned by `@semio-tech/framework-surface-rs:wasm`, whose managed route validates the produced package against that suite. No package was rebuilt here.
