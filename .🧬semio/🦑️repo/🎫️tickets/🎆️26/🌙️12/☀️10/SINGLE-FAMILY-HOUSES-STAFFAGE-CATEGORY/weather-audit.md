# House conditions audit

The live house path resolves a selected civil date, fixed-site sun, normal or overridden cloud, temperature, precipitation, wind and snow. The resolved daylight and weather feed `houseSceneAppearance`, then the discrete outdoor activity, surface finish and garden key. Night, strong wind and heavy rain choose sheltered activity; snow over 2 cm chooses the snow activity when other shelter conditions do not take precedence. Those activity bands are conceptual, not simulated human behavior or hourly observations.

## Actionable gap: generated parcel materials miss snow and wet treatment

In `🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts`, `houseFinish` at line 163 recognizes snow and rain, but `weathered` only changes material IDs in the `exposed` set at line 160. The garden's `paint` function at line 197 names generated materials `site-<hex colour>`, not `site-bed` or `site-edging`. At line 580 the generated and authored materials are mapped through `weathered`, so generated bed/edging/plant colors never match the set. Thus the authored lawn and roof can turn snowy or wet while neighboring generated beds and plant material remain unchanged. The optional off-parcel landscape has its own explicit snow treatment; this finding is about generated parcel geometry.

Recommended improvement: classify exposure by semantic surface/element role rather than RGB-derived material IDs, and apply weathered materials only to exposed upper-facing snow surfaces or add an explicit snow layer so walls, trunks, and flower colors are not indiscriminately whitened. Preserve the clear/snow/damp cache bands and apply the same treatment to styled 2D and 3D representations. Add a language-agnostic test comparing actual generated parcel bed/edging surfaces under clear, damp, and snow conditions, with a third-party color or geometry oracle. Avoid blanket retinting every plant: snow accumulation on vegetation depends on orientation, canopy and weather.

This conclusion is a read-only source audit; no visual browser or renderer run was made in this turn. No source was changed.

Implementation read-back confirmed dedicated `site-bed` and `site-edging` materials. The remaining rendering problem is that the snow material affects the entire closed solid, including vertical faces. Surface caps are being checked against the actual modeled geometry.
