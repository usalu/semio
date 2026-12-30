# Analytic linework in browser sections

The browser now trims B-rep curves against the placed cutting plane before camera sampling. The sampler evaluates the plane on rational Bézier controls, accepts or rejects a span via its convex hull, and isolates crossings with subdivision and a bounded root solve. Stroke segments are built only after the retained curve interval is established. This preserves portions between two removed endpoints even when the previous screen-space chord was flat enough to miss the entire retained interval. The browser’s surface caps and hatching still use the sectioned tessellation.

## Verification

- A nearly tangent circular GLB regression failed before the change and now emits the expected visible SVG path. Three.js independently agrees with the rounded projected endpoints.
- A weighted cubic spline fixture verifies all retained intervals across three plane crossings, in both trim directions. Its clipped endpoints match the independent Three.js rational curve evaluator.
- The full renderer and B-rep curve run `20261230T055351689Z-28682-sv54dg` passed 185 tests and 17,186 assertions, including Chromium, dense mesh cutting, the WebGL export and existing B-rep vectors. Release preflight resolved runtime imports from 107 pinned sources and the two release gating laws passed.

## Native and release

The decoder-owned native B-rep merge now has an overflow-checked fallible path that still yields uncertified topology. Existing generic merges do not yet use this path. Native cutter results can be transferred into funded pages with provenance and retirement, and a funded native projection reader exposes source triangles without flattening. Native stage compilation and production routing remain outstanding.

Both managed release producers and both scoped Cargo lock updates are confirmed live. No renderer candidate receipt is present, and the previous Pages package remains at `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. The local leaked-process dry-run request `e97beba3cd0e` was submitted; there is no cleanup result yet. No commit or push was made.
