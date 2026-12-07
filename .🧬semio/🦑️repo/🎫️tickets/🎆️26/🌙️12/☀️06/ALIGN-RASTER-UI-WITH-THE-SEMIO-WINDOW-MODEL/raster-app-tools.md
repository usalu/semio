# Raster App Tools

Raster edit mode registers layer selection, pixel selection, painting and color sampling as mode-wide framework tools. Composite alone registers the pan utility. The window render selects its per-window utility first, then the active mode tool, then layer selection. Tool shortcuts are declared on the tools.

The JSON tool list is a language-neutral fixture for the Rust mode test and is decoded independently with serde_json. The first repository test-file call did not return after five minutes and was cancelled; the crop test-file call returned exit 2 without running tests because it could not verify the nested Cargo target, although the companion crate mounts it. The companion-target test-file call timed out after 300 seconds without a result.

Crop to Selection is an Inspector action with English and German labels. The transform producer checks that the pixel selection belongs to the selected layer and current pixel extent, then scans one paged span per cooperative turn to calculate bounds before emitting a normal crop leaf. A JSON span fixture is checked against an independent pixel-by-pixel serde_json oracle.

Selection merge uses a Composite-only view action with a bounded enum and an exact-window retained WindowConfig mutation. Its language-neutral fixture covers the accepted and rejected values.

The retained camera and zoom routes now publish WindowConfig to the addressed Composite or Navigator window. Composite viewport size is stored on the Composite window, and each update preserves the remaining window fields.

Navigator recentering uses the app command `recenterComposite` with `targetWindowId`, `x` and `y`. The framework capture hook selects the same linked Composite used by rendering; the retained reducer rejects a stale or non-Composite target and preserves its zoom and settings. The command unit test checks a JSON fixture and verifies preservation. `repo test-file` could not verify the nested Cargo target and ran no tests (exit 2).

The published component descriptor is `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json`. Prior ticket evidence names `repo capacity run --memory=10240 --jobs=1 -- repo ./📜️script.ts components describe raster --profile prototype --facet browser` as its governed regeneration route. The browser playground launcher additionally validates and activates the component. Regeneration is deferred until the current guest compiles; the shared/prototype editor Cargo check is queued for memory.

The same panCanvas utility is declared for both Composite and Navigator, with its active state scoped to each window instance. The shared/prototype Raster editor Cargo check is queued under the repository memory governor (session 2043); no verdict has been returned.

All nine tool icon IDs and panCanvas resolve to existing catalog SVGs. A read-only native WGPU audit found selectLayers calls paint2d_pick_layer on primary release and hover; an empty hit does not clear selection.
