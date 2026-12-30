# 12: faces from points that leave their plane

**Changed.** `make_planar_face_from_points_fit` (`🛠️operations/🧱️primitives`): points within 1e-4 of the loop extent of their best-fit plane are moved onto it; four points farther off give a bilinear NURBS face through them. `planar_face_from_points_sync` wraps the new `planar_face_from_points_fit_sync`. Typed reports `surface.points-flattened` and `surface.face-bilinear` (largest deviation, English and German). Fixture, Rust test, three.js oracle.

**Still refused.** Collinear loops. Five or more points farther off than the snap limit: a correct result needs several triangle faces, but the operator returns one face. Repeated neighbouring corners (not part of entry 13).

**Not wired.** The retained flow operator `brep.surf.planarFace` (`plan_polygon_face_points`) and generation3d's `fit_plane` pre-check still refuse.

**Wiring to the notice contract.** `00-result-notices` was not there: the eager `planar_face_from_points_sync` (flow `evaluate`, spatial-kernel generic invoke, CAD, process3d) drops the report.

**Needs a verdict.** `semio-framework-3d-brep-construction`, `semio-framework-3d-brep-engine` tests and the constructors `🟦️.ts` (not run).
