# Signed Capture Transition Audit

The supervisor runs shell-first, shell, then shell-index sequentially and stops on a failed stage. Each creates and deletes its own Space and browser profile, while the Hub and shell remain running. Shell-first and shell both request capture at 🗑️generated/gis-map-signed-viewer.png; a successful warm run overwrites cold. An existing file may be stale if a subsequent run fails before capture, so correlate the stage log and file time before presenting it.

Capture is late: Terrain creation, demo, history, reload and role switch and Map creation, edit, history, reload, Viewer mount and same-document assertions all precede it. Warm shell additionally performs full raster import and export and reload undo/redo checks first. Any failed or timed-out step blocks the screenshot and the supervisor will not reach later stages.

The current script screenshots the Viewer surface, not the full viewport, once its canvas is visible. This avoids surrounding session UI, but visibility does not establish that the map or tiles have painted meaningful pixels. The stage logs the capture path in its observed JSON after the test proceeds, or in failure diagnostics if a later assertion fails. There is no recordVideo option in this Playwright persistent context and no video artifact is produced. Profiles are removed after the context closes.

Static inspection only; no browser, Hub or test was started.

## Independent Signed Map Capture

A separate shell-map case can use the same signed broker, disposable Space, Map creation, Viewer identity check and cleanup, independently of Terrain, while keeping all existing acceptance stages and pass criteria unchanged. Run it before the Terrain stages or attempt it on their failure while both owned services remain alive; report its result separately.

The actual TiledMapHost publishes a canvas and an alert when the renderer is unavailable, but no positive DOM draw-ready marker. The existing GIS2D device harness uses repeated canvas screenshot pixel signatures (more than two distinct colors) together with observed delivered and settled tiles. That is an existing real render witness, subject to basemap network and signed-shell fixture differences; inspect the captured image rather than treating canvas visibility alone as proof. Viewer exposes no accessible feature label without hover in the inspected configuration.
