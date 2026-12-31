# Mounted skin regressions

The shared skin fixture intentionally contains three four-influence sets per vertex; the failing device-limit cases exercise the extended GPU texture path. The current influence binder only accepted one set and no longer exported the lookup and CPU deformation functions required by the retained stage.

The binder now validates and preserves every four-influence set, gathers expanded corners, normalizes across all sets, publishes the first set to Three.js attributes, and retains the complete table for GPU rendering and CPU picking. Zero-weight vertices use the first joint at full weight. The existing typed four-influence path retains normalized Float32Array weights without copying.

Verification: the ticket-local rig-open Vitest config ran exactly that file: 13 passed. Bun ran the skin stage and influence binder suites: 8 passed, 117 assertions. These include the independent Three.js CPU pose comparison, expanded corners, GPU texture limits and context loss, four-influence binding, and invalid input. No transport bar or timeline tests were modified.

The Chromium WebGL stage check also passed from the current source, including layered skin data, restoration and retirement, and repeated edits. The restored render matched the prior raster exactly. A camera move and an object transform required zero bone texture uploads, one pose edit uploaded once, and presenting the same edit again uploaded zero times. WebGL draw and release reported no errors. Run `20261230T155504464Z-24047-qbg6ys`.

## Shortened or inconsistent skins

Rig lane parsing validates the skin's node list independently of mesh data; the stage binds an instance to a separately produced geometry later, so a valid lane can reference geometry whose joint index exceeds the assigned skin's joint count. Shortening a skin in an edit reaches the same mismatch.

The stage caches the largest referenced index by geometry and attribute revision, validates the complete table and the standard four-slot attributes before CPU or GPU skinning, and retires only that draw's skin when invalid. Morphs and other draws continue; the existing localized skin-inconsistency problem is shown, distinct from the device limit. Three.js can fetch every standard slot even when its weight is zero, so the guard checks every index. Revised attributes are rechecked and recover when fixed.

The neutral shortened-skin fixture exercises valid → shortened → recovered skins and a revised zero-weight invalid index, in English and German with both four and twelve influences. Focused rig-open Vitest: 17 passed. The two Bun skin suites: 8 passed, 117 assertions. The local typecheck request remained queued behind host capacity and was not completed.
