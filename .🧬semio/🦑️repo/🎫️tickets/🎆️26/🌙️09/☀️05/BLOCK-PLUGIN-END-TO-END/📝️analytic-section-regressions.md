# Analytic section regressions

Run `20261230T161151821Z-35420-l61xyy` failed the torus meridian area by 63.805 pixels at azimuth 0 and the cylinder near-axis area by 1176.782 pixels.

The current torus entry only dispatches plane-parallel annular cuts: it returns when the plane normal has a radial component. Thus central meridians fall back to the faceted mesh. Its adjacent `offset.ts`, `oblique.ts`, and `intervals.ts` remain present but are not imported by the entry. Earlier ticket note `📓️torus-section.md` reports a complete dispatcher and combined run `20261230T081518379Z-67667-sw64kn` passing 14 tests and 8935 assertions including meridian, offset, connected, tilted and perspective cuts. Reconcile or restore that complete validated dispatcher with those surviving helpers; fixing the single meridian case would leave the later fixture requirements unsupported. No historical source checkpoint was located in this audit.

Cylinder `sectionCylinder` uses a four-corner axial path only when the relative axial dot product is at most 1e-9. The integration test exercises lean 0 and 1e-5; the latter falls into the ellipse parameterization, whose center and axes scale as 1/axial. This is numerically ill-conditioned for near-axis cuts and can cause oversampling/refusal and mesh fallback. A stable parameterization along finite cylinder height with adaptively sampled two side curves and cap chords should handle nonzero lean without cancellation; a four-corner rectangle is exact only at zero axial dot. Verify against existing independent area and capped-conic cases. This is a source-based diagnosis, not a traced proof of the particular fallback branch.

No production code was changed; no build or test was started during this audit.
