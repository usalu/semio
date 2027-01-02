# DXF browser acceptance

`dxf-map.mjs <assembled site> [port]` opens the map editor, exports the existing demo as a baseline, drops DXF into the map canvas, waits for the saved status, reloads, exports GeoJSON through File → Export Map File, verifies existing features by ID, and asserts exactly two added world-coordinate geometries. Its circle and line reproduce the authored fixture and expected coordinates from `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️unit/🦀️.rs`, `a_foreign_drawing_keeps_its_world_offsets_and_refuses_coordinates_off_the_globe`. GIS interprets DXF drawing coordinates as longitude/latitude; this fixture intentionally uses valid geographic coordinates, not projected metres. The existing `geo` test oracle covers geometry measures in the same suite, not this exact foreign-file case.

Run `repo tools exec --light node -- <ticket>/site/dxf-map.mjs <assembled-site> 7362`. Node syntax check passed; no browser launch or production-build validation was performed. The runner tests GIS-owned DXF conversion linked to Stdio libraries, not standalone Stdio plugin activation.

## Supported GPX case

Run `repo tools exec --light node -- <ticket>/site/dxf-map.mjs <assembled-site> 7362 gpx` for the supported editor transfer route. The hand-authored GPX 1.1 contains one waypoint and one route with the same explicit longitude/latitude pairs; after save and reload the runner compares existing features and exact GeoJSON geometry of the two additions. Node syntax passes; browser execution is pending. The default DXF case is diagnostic only: the current editor transfer `FORMATS` and drop arguments do not include DXF, even though the lower-level artifact composer declares it. No independent XML oracle was run.

At 06:37 UTC the managed DXF attempt against the actual Pages checkout reached the editor but never created a saved document. Source inspection established that desktop map import accepts GeoJSON, GPX, KML and CSV. DXF is available in the separate GIS artifact composer, so the drop attempt is retained as a diagnostic only. At 06:44 UTC the same browser harness passed its supported GPX case on the actual Pages checkout (run `20261227T064119528Z-64089-nrpvae`, exit 0). The exported map retained all 305 demo features and added the exact GPX waypoint and route. The import took 1.333 s and the reopened editor was ready after 1.232 s.

The existing `fast-xml-parser` independently validated the GPX fixture and recovered the same waypoint and route longitude/latitude pairs as the browser assertion. The oracle ran from the locked Node dependencies without adding a runtime dependency.

## Pages release verification

The default `tests/verify-pages.py` suite now includes the supported GPX browser case; `--suite gpx` selects it alone. The shared Pages server chooses a dynamic port, and GPX uses its `localhost` origin, distinct from the other browser suites’ `127.0.0.1` origin. The runner also accepts an existing origin directly. A nonzero GPX process exit fails Pages verification. The existing independent XML and geometry oracle remains unchanged.

The lightweight orchestration test covers default and selected routing, the GPX arguments, and failure propagation; it passed. `node --check` passed for the runner. No new browser run was performed for this wiring; the prior actual Pages GPX browser run above remains the behavioral evidence. DXF remains diagnostic.
