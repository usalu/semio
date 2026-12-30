# Play Release Prerequisite Readiness

The held release command selects release mode and accept-release-norms verifies that the Original authority is release before building, publishing, verifying, and running all Norm browser routes. Its declared build dependencies contain every listed prerequisite, job and component-pass task. This check compares declarations only; it does not claim their execution succeeded.

The repository-resolved Playwright 1248 Chromium and headless-shell executables exist and are executable. Their presence does not prove a browser launch or route success.

The standalone map-tiles task has no task dependencies, including Assets. It writes the checkout output .🧬semio/🗺️map, not the native products partition. The previously observed held root source-0bd78481/.🧬semio resolves to the live checkout .🧬semio; another held root must be checked independently. As observed, all 198 raster and 198 vector files through zoom 10 were absent. This is not a failure: prefetch is the declared way to create them.

The official task command in the held root is `repo --tool=semio --workers=off run @semio-tech/semio-tech-play:map-tiles --configuration=release --parallel=1 --exclude-dependencies --skip-cache --skip-remote-cache --output=stream --language=en`. The current defaults issue four concurrent requests in batches separated by 120 ms, with a 30-second per-request timeout and 2 MiB maximum per tile; vector TileJSON may be requested multiple times by the first concurrent batch. Read-only HEAD checks returned 200 for the OSM root raster tile and OpenFreeMap TileJSON; full prefetch and browser execution were not run in this audit.
