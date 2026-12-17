# Band-saw circular piece kernel

`band_saw_piece_prism_sync` constructs one planar wire with a single exact circular edge and extrudes it through the specified Z levels. It checks finite data, positive radius and height, signed sweep below a quarter turn, agreement of both edge endpoints with the circle and sweep, nonzero edges, and counterclockwise curved area. The caller must prove that the outline is simple and lies within the intended stock; the constructor does not prove containment or self-intersection.

The isolated native test uses the shared band-saw fixture to construct complementary pieces with positive and negative sweeps, compare analytic areas, classify points on either side of the curved edge, and reject mismatched sweep and inverted levels. The isolated native test passed, and the complete retained 29-test inference binary passed. This binary predates the subsequent band-saw contour process integration.

## Independent contour oracle

`band-saw-contour-oracle.mjs` integrates the clipped annular kerf in the canonical fixture using one million midpoint slices and checks convergence against 500,000 slices. It independently builds the two retained pieces with Three.js circular arcs and extrusions, checks counterclockwise outlines and opposite signed arc sweeps, and measures their triangle volumes. The integration gives 8.515157082548101e-7 m³ removed; Three.js gives 8.515242118112543e-7 m³, differing by 8.50e-12 m³ due to sampled geometry. The separately evaluated closed-form clipped-disk antiderivative gives 8.515157082623903e-7 m³. The fixture expected value was corrected to the latter, with remaining stock volume 0.00012714848429173762 m³. This confirms the symmetric radius ± kerf/2 convention for this fixture; it does not validate native replay.
