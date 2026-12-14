# Map Polygon History Review

The Map move handler emits a region-property mutation for each changed exterior and holes. The shared dispatch implementation encodes the parent mutations into one vector and sends it in one composition group. The GeoJSON exporter reads `ring` first, exports `holes`, and accepts all numeric coordinates in each position. This source trace is not a live Undo or codec result.

A new native cold-path regression imports the neutral polygon as GeoJSON, calls the real move handler, applies both diffs, exports and reimports the result, and applies both inverses in reverse order. A separate mounted Undo/Redo law exercises one position move that emits both longitude and latitude changes through the same command path. The latter is not a mounted imported-polygon test: the existing registered app fixture starts its own default document, and this review did not establish an owned helper for seeding it with the GeoJSON pair. A mounted polygon Undo/Redo run remains necessary.

Neither new Rust test was run because the managed build stores remain unavailable and heavy builds were excluded. The earlier helper-only and SQLite result is recorded in [the polygon move report](map-imported-polygon-move-2026-12-13.md). No browser or production source behavior was changed in this follow-up.
