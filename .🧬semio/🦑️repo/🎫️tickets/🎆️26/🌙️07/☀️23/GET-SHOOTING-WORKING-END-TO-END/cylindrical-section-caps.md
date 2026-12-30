# Analytic cylindrical section caps

Shooting’s browser renderer now constructs the plane–cylinder ellipse when a complete version 2 cylindrical B-rep band, two compatible planar caps and their seam trims agree geometrically. The cut may lie between the end caps, cross one or both end caps, or run parallel to the cylinder axis. One closed tessellated section loop must corroborate the analytic cap. The renderer projects the ellipse and samples its outline with a screen-space error bound, using the same loop for the cap fill, hatching, section lines and occlusion. The projection accounts for oblique planes, source translation, nonuniform scaling and perspective. End-cap intersections contribute straight segments. For nearly parallel cuts, error bounds and sampling are restricted to the retained arc. Unsupported trims, incompatible tessellation and extreme near-plane projections use the existing tessellated section path.

## Verification

- One-end and two-end oblique cuts agree with dense independent ellipse sections clipped using polygon-clipping and measured using Three.js. Parallel and nearly parallel cuts agree with Three.js numerical area references. The focused run passed 14 assertions. Chromium WebGL PNG preview and export paint the analytic cap outside the eight-facet silhouette, with transparency outside the true radius.
- The combined geometry and renderer suite passed 188 tests with 17,211 assertions in `20261230T060908997Z-81359-mxmk62`.

- The original eight-facet cylinder case underestimated the projected oblique cap area by about 1,177 square pixels. Its new outline meets the area threshold against a dense independent Three.js ellipse. The same test checks placed nonuniform scaling and confirms that an inconsistent pcurve uses the expected faceted area.
- Browser, B-rep, and Chromium renderer suites passed 186 tests and 17,192 assertions in `20261230T060051660Z-53480-ptbc0v`. Runtime imports resolved from 109 pinned release sources, and the two release gating laws passed.
- Native now has a narrow independently checked box recognition path into its existing constructor, plus staged authored-curve half-space clipping and retained frustum projection. The Rust paths and their integration have not been compiled or run under current capacity. The constructor subset expressly uses fresh labels and does not provide generic certified import.

## Release

The fresh browser-core producer, renderer-only stage and scoped lock refreshes are live. No candidate receipt exists. The physical Pages checkout still has previous verified receipt `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. No commit or push was made.
