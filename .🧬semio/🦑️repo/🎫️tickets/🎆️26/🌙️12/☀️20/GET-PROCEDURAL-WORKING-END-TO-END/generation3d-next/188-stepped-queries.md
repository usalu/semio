# 🪜️ 188: stepped surface intersection and mass properties

- `surfaceSurface`: P1 `SurfaceIntersection` (161) behind `BrepQueryJob`; the sync form drains it.
- `massProperties`: `MassPropertiesJob`, one face per step (`FaceMoments`, `solid_analytic_mass`); `mass_properties` drains it. The direct operator is the same stages; the inside-out notice comes from the same pass instead of a second quadrature.

## Stay one call
- `intersect.curveCurve`, `curveSurface`: the operators use `original_curve_curve_hits` / `original_curve_plane_hits`, closed forms with a fixed number of hits. Constant work, nothing to step or cancel. (The general subdivision intersectors are not reachable from these operators.)

Limits: one face quadrature, and one intersection unit (seed row, marched branch), are uninterruptible; mass copies the body at admission; shell watertightness runs in the last step.

Nothing compiled; Node oracle passed. Tests: `queries_run_in_stages`, `a_stepped_mass_is_the_analytic_mass`, `stepped-queries.test.ts`, mass tests of analysis and engine.

Reviewer: bit equality of compound mass against the former loop; no other caller of the removed import; the saddle/flat-grid row intersects (`stepped()` expects success).
