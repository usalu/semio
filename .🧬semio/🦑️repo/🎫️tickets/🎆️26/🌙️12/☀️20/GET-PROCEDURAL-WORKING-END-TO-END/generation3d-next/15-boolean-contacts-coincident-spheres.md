# 15: faces on one sphere

**Changed.** `imprint_face_pair` no longer intersects two faces on the same sphere (`boolean.surface-intersection` before) when at least one has a non-seam boundary edge. The neighbouring pairs imprint the boundaries; identical pieces go through the existing coincident-face rule. The result is exact, so no notice.

**Still refused** (not done, too large to do well now):
- two complete spheres with the same centre and radius but different seams (no boundary to imprint);
- marching contact that traces nothing (tangential or off-trim): `IntersectError` carries only a string, no contact points to test against the trims or to trace from;
- a fitted-approximation fallback for unsolved pairs.

**Tests.** `plane-cuts` Rust and TypeScript tests with new fixture `split-sphere` (analytic volume/area, manifold-3d). Needs a verdict: `semio-framework-3d-brep-boolean`, the `plane-cuts` TypeScript test. **Never executed**: that the halves actually stitch watertight is read from code only.
