# Conical sections and ordered cutter bounds

The browser recognizes the native capped-cone pattern in v2 exchange. It checks the analytic surface, base ring, oriented repeated seam and parameter-space trims. The browser then derives the section ellipse from the placed cone and plane. A plane that also meets the base yields an ellipse arc and straight chord. The cap uses the sampled analytic contour for fill, hatch and lines only when it corroborates one closed tessellated section loop. Parabolic and hyperbolic cuts retain the existing tessellated section. A conservative envelope allows a separate cutter in the same shot without losing the analytic cone cap; an interacting curved B-rep still requires native topology.

Ordered subtraction now records the bounds of the retained boundary while collecting its faces. It reuses these bounds for numerical tolerance and broad-phase tests on subsequent cutters. A cutter entirely in a previously removed region is skipped. Reconstruction recenters on the remaining stock. The prior behavior rejected a curved tool whose analytic envelope met the initial stock but was separated from the surviving stock.

The later [base-trimmed cone sections](conic-branches-and-half-space.md) pass extends this work to parabolic and hyperbolic sections and to planes through the apex.

## Verification

- The combined geometry, renderer and Chromium run `20261230T063712423Z-78889-ycgba9` passed **208 tests and 17,449 assertions**. The pre-change horizontal cone section missed the independent area by about 406 square pixels. Three.js plane cuts through 4,096 sampled cone generators verify a normal section, an oblique section and an oblique section meeting the base. The updated boundary meets the fixture's area threshold.
- Chromium and Sharp verified opaque cap pixels outside the eight-facet silhouette, transparency outside the analytic cap, preview/export agreement and reuse beside a disjoint cutter. Chromium without the analytic attachment leaves the same extra cap sample transparent. Independent Three.js and Manifold fixtures cover the retained bounds and mesh Boolean.
- The combined run exposed a stale decoded-cache test after the estimator began requiring a finite byte budget. The repaired test uses a finite safe-integer budget and distinguishes reused nodes, geometry and texture data from an independent image buffer. The runtime budget policy is unchanged.
- The release preflight resolved runtime imports from 115 pinned source files and both release gate laws passed. The managed stage and fresh core producer remain live and are waiting on capacity. The Pages checkout still has previous verified receipt `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. No candidate receipt was emitted.
- The native contour weld and per-pair staged cut flow are separate authored steps. Their independent fixture oracles passed. Rust compilation, full native shot routing and a v2 topology exporter remain open.
