# 100 · Distance between general faces, edges and solids (refusal entry 11)

## Found in the live tree
`distance_solid_solid` (exact: planar polyhedra, full spheres; else refusal), `analysis::shape_distance` (sampled, not certified), `original_solid_distance` (certified pairs only), `PlanarClosestJob` (planar face cursors). No bounded general search existed.

## Change
- New `queries::mass_properties::SeparationJob` (`📐️general-distance/`): median-split hierarchy, cells on analytic surfaces/curves with a second order Taylor enclosure, Bezier pieces (blossoming) on splines, trim classification, damped Newton for the upper bound, containment test at the end. Stepped; dropping it cancels. Answer: `lower`, `upper`, `tolerance` (1e-7 · size), two points. Budget 400 000 cell pairs, after which the wider bounds are reported.
- Direct: `distance_solid_solid` / `distance_sync` use it for curved pairs (exact paths kept), `shape_distance` uses it always (`ClosestPair.lower` added). `CURVED_DISTANCE` removed.
- Retained (flow): `plan_general_distance` as a `PlanarClosestJob` cursor, taken when the certified query answers `UnsupportedOwner`; curved faces no longer enter the planar cursor. Unmet tolerance: notice `brep.measure.distance-bounded` (EN/DE).
- generation3d `analysis.distance`: own stepped `DistanceJob` (64 pairs per fuel unit), same notice.

## Verification
- Not compiled, no Rust test run. All patched Rust files parse with rustfmt.
- `manifold-3d` under Node reproduces all nine curved fixture values within its faceting error (largest deviation 2.3e-4 at 256 segments; the committed test uses 128/64 with bound 0.0084).
- Needs verdicts: `semio-framework-3d-brep-queries` (unit), `…-brep-analysis` (`analysis-queries`, `measurement-laws.test.ts`), `…-brep-engine`, spatial-kernel session, flow brep extension, generation3d geometry `analysis-measure`. The TypeScript test was not run with bun.

## Not covered
- Bare surfaces and untrimmed unbounded geometry stay refused (no extent).
- `distance_sync` returns a number only: it cannot say that the bounds stayed wide.
- generation3d progress shows a constant 0.5 (the search has no known total).

## Reviewer: check
1. Lower bound soundness: `taylor` second derivative bounds (skewed/scaled frames, cone `v` range), `blossom`, and that `classify` never drops a cell with area inside the trim (periodic unwrapping, poles, seamless periodic faces, `point_in_face_uv_closure` on full sphere/torus faces).
2. Budget behaviour on continua (concentric spheres, coaxial cylinders): bounds stay true and time stays acceptable in debug tests.
3. Retained accounting: the general cursor allocates inside `step_planar_closest` without capacity receipts and frees on drop; decide whether the retirement law needs a quoted close.
4. `plan_face_distance` now returns `None` for curved faces (sphere + vertex excepted): no existing test should expect the old job.
5. Flow and widget output is the upper bound.
