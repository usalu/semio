# 🔎 Engine audit: B-Rep features, intersections, evaluation and topology

Read-only audit. No builds, tests or repo-modifying git commands were run. Every claim below is from reading code; anything not confirmed by reading is marked **unverified**.

Path bases used below:
- `B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep` (kernel)
- `E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep` (operators)

Severity: **wrong-result** (returns wrong geometry or silently ignores input), **missing-promised** (declared but not delivered), **missing-useful** (absent capability a parametric modeller needs).

## 1. Top findings

| # | Sev | Finding | Evidence | One-line fix |
|---|-----|---------|----------|--------------|
| 1 | wrong-result | `filletVariable` blends only one arbitrary edge of the whole solid. Its input has no edge selection. | `B/⚙️engine/⏱️operation-jobs/🦀️.rs:241` (`all_edges(..).first()`); `E/🧾️register-operators/🧮️booleans-transforms-and-solid-features/🦀️.rs:170` | Add an `edges` input; refuse unless exactly one edge is selected. |
| 2 | wrong-result | Intersection curve–curve and curve–surface return a **polyline through unordered hit points**, declared as `wire`. One hit becomes a vertex on a wire channel. `tangent`, `multiplicity`, `t_a`, `t_b` are dropped. | `E/🧲️features-intersect-evaluate-and-topology/🦀️.rs:146-148, 161-163`; `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧰️operator-registration/🦀️.rs:157-165` (via `wire_from_points`); `B/⚙️engine/🔍️intersection-evaluation-and-measure/🦀️.rs:16-27`; declared at `E/🧾️register-operators/🔍️intersection-and-evaluation-operators/🦀️.rs:45, 57` | Return typed hit records and emit curves only from traced intersection curves; never join points into a wire. |
| 3 | wrong-result (unverified) | `draft` on planar faces rotates by the sign of the intersection line's arbitrary direction. The pull direction is never used, so the taper can go inward. The draft test asserts only that the two signed volumes are symmetric, which cannot detect the wrong sign. | `B/🛠️operations/↔️offset/🦀️.rs:796-822`; test `B/🛠️operations/↔️offset/🧪️tests/🔬️unit/🦀️.rs:129-152` | Orient the rotation so the face moves toward `pullDirection`; assert the sign in the test. |
| 4 | wrong-result (unverified) | Round offset corner is applied to **every** two-face edge at `|distance|`, including negative (inward/shell) offsets. The doc says Round is only for convex positive offsets. The cylinder-shell oracle expects a sharp cavity. | `B/🛠️operations/↔️offset/⏱️jobs/🦀️.rs:470`; doc `B/🛠️operations/↔️offset/🦀️.rs:41`; oracle `E/🧪️tests/🔬️unit/🐚️original-cylinder-shell.test.ts` | Use Round only for `distance > 0`, or prove the inward case matches the sharp oracle. |
| 5 | wrong-result | `defeature` ignores the input geometry. It builds an empty extraction and returns a regenerated box from recognised face counts (1, 2 or 20 faces only). Its test measures the box it constructs, so it is tautological. | `B/⚙️engine/⏱️operation-jobs/🦀️.rs:310-316`; `B/⚙️engine/🧠️native-registry/🧊️solid-publication/🦀️.rs:87-91`; test `E/🧪️tests/🔬️unit/🧹️retained-defeature.test.ts` | Keep it, but rename it as recognition-only stock restoration; test it against the input's boundary (oracle), not its own output. |
| 6 | wrong-result | Chamfer validates only `min(d1, d2)` against adjacent edge length. `f64::min` ignores a `NaN` `d1`, so `NaN` passes. | `B/🛠️operations/🎨️blend/⏱️blend-job/🦀️.rs:128-131`; `B/🛠️operations/🎨️blend/✅️blend-validation-and-geometry/🦀️.rs:49-67` | Require both distances finite and positive; check `max(d1, d2)` against adjacent lengths. |
| 7 | missing-useful | Any blended face with an inner loop is refused, so filleting the outer edges of a plate with a bore is refused. Fillets also require plane/plane or plane/cylinder-cap edges only. | `B/🛠️operations/🎨️blend/🔪️face-surgery/🦀️.rs:111`; `B/🛠️operations/🎨️blend/🩹️blend-patches/🦀️.rs:173` | Support inner loops (trim the boundary ring per loop); extend edge types (see §3). |
| 8 | missing-useful | Variable fillet is plane/plane only and a single edge only. Corners are trihedral only; a partial corner needs a planar closing face. | `B/🛠️operations/🎨️blend/🩹️blend-patches/🦀️.rs:299`; `B/🛠️operations/🎨️blend/🔺️blend-corners/🦀️.rs:66, 117` | Add a general corner (rolling-ball patch for ≥4 valence) or refuse with a message naming the valence. |
| 9 | missing-promised | Cancellation and progress are not honoured on the synchronous operator path. It runs the job with an unbounded step budget. The `drive` loop has no cancel check. The cancellable job exists, but whether the operator runtime uses it is **unverified**. | `B/⚙️engine/⏱️operation-jobs/🦀️.rs:534-541` (`usize::MAX`); `B/🛠️operations/⏱️staged/🦀️.rs:50-56` (no `cancel` in file); CLAUDE.md progress/cancel rule | Route all feature operators through the stepped job path and emit progress per unit. |
| 10 | wrong-result (unverified) | Open-shell rim: the plan unit is taken at `:666`, then `return Ok(StageStep::Working)` at `:687` skips building the wall when no neighbour is found. The wall would be silently omitted. | `B/🛠️operations/↔️offset/⏱️jobs/🦀️.rs:666, 687` | Return an error for the no-neighbour case; keep `:690` only for the intended open–open skip. |
| 11 | wrong-result (unverified) | Evaluation on the operator path has no finiteness or domain check. `curve_point` and `surface_point` call `eval` directly. `curve_tangent` returns the raw first derivative, not unit length. The original-handle path does check `is_finite`. | `B/⚙️engine/🔍️intersection-evaluation-and-measure/🦀️.rs:34-40, 90-92`; checked variant at `:50-60` | Validate `parameter`/`u`/`v` are finite and inside the domain on the operator path; document tangent normalisation. |
| 12 | missing-useful | No hole, counterbore or countersink operator is registered. The registered solid ops are fillet, fillet-variable, fillet-edges, chamfer, chamfer-asymmetric, chamfer-edges, shell, draft, offset-solid and defeature. | `E/🧾️register-operators/🧮️…/🦀️.rs:150-276` | Add a hole feature built on the existing bore/opening primitives. |
| 13 | missing-useful | Selection is label-only (`SelE`/`SelF` via deconstruct labels). There is no geometric pick or query to select edges/faces by position, tangency or adjacency. | `E/〰️analytic-curves/🧊️deconstruct/🦀️.rs`; `E/🧾️register-operators/🧊️schemas-primitives-and-curves/🦀️.rs:37-38` | Add selection queries (by plane/radius/adjacency/tangent chain) that return label lists. |
| 14 | missing-promised | `deconstruct` declares an `errors` output that is always empty. | `E/〰️analytic-curves/🧊️deconstruct/🦀️.rs:167` (`reset_empty("errors")`) | Populate per-selection refusals or remove the channel. |
| 15 | missing-useful | Shells and offsets of non-planar solids use Round corners, which need `fillet_edges`. That fails on curved edges, and so do sphere, torus and cone shells. | `B/🛠️operations/↔️offset/⏱️jobs/🦀️.rs:754, 428, 470` | Support general offset corners (rolling-ball on curved supports) or refuse early with the edge type named. |

Also noted (lower priority):
- Surface–surface output is named `wires` but holds 3D curves (`E/🧾️…/🔍️…/🦀️.rs:68-70`; `E/🧲️…/🦀️.rs:182`).
- `section` and `surfaceSurface` error on empty results instead of returning an empty list (`E/🧲️…/🦀️.rs:113-115, 179-181`).
- Intersection default tolerance is `0.001` (`E/🧾️…/🔍️…/🦀️.rs:44`), while blend uses `Tol::DEFAULT` 1e-7 and `BLEND_EPS` 1e-10 (`B/🛠️operations/🎨️blend/🦀️.rs:22-33`). Fillet and chamfer take no user tolerance.
- Duplicate helpers: `all_edges` at `B/⚙️engine/🏷️validation-gate-and-labels/🦀️.rs:104` and `B/⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs:179`; `scoped_solid_edges` at `B/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs:152` and `…/⏱️operation-jobs/🦀️.rs:193`.
- `debug_*` tests left in: `B/🛠️operations/↔️offset/🧪️tests/🔬️unit/🦀️.rs:7, 164`.
- Curve–curve general path is sampling plus Newton with `N = 24` (`B/💡️queries/✂️intersect/➰️curve-curve/🦀️.rs:261`). Tangent or closely spaced hits can be missed (**unverified**). Surface–surface falls back to `general_marching` for unhandled pairs (`B/💡️queries/✂️intersect/🏄️surface-surface/🦀️.rs:78-80`), and empty marching results are not reported as an error (**unverified**).

## 2. Operator matrix (declared vs implemented)

| Operator | Implemented geometry | Refusals / silent behaviour | Tests / oracle |
|---|---|---|---|
| `brep.solid.fillet` (all edges) | Convex plane/plane edges (cylinder patch), plane/cylinder cap circles. Trihedral vertices, all incident edges blended or exactly one. | Explicit errors for curved, non-convex, non-trihedral, holes, radius ≥ adjacent edge length (`validate_blend_request`). | Manifold oracle (`🟠️original-box-all-edge-fillet.test.ts`); Pappus cap test in blend unit tests. |
| `brep.solid.filletVariable` | Plane/plane straight edge only (cone envelope). | **Wrong-result**: blends `first()` edge of the solid (#1). | Monotonicity only (`blend tests:167`); no oracle. |
| `brep.solid.chamfer` / `chamferAsymmetric` | Plane/plane (cut face), plane/cylinder cap (cone frustum). | Validation uses `min(d1,d2)` only; NaN `d1` passes (#6). | Manifold oracle (`🧰️original-box-all-edge-chamfer.test.ts`, `🔶️original-oriented-chamfer.test.ts`). |
| `brep.solid.filletEdges` / `chamferEdges` | Same as above, restricted to selected edges. Positive/finite and membership checked (`scoped_solid_edges`). | Same blend limits as above. | Via box fixtures; **unverified** coverage for non-box solids. |
| `brep.solid.shell` | Planar-only: sharp offset. Otherwise Round corners. Open faces handled in `OpenShellJob`. | Open-rim skip can drop a wall (#10). Round used for inward offsets (#4). | Box and cylinder oracles (`🐚️…test.ts`). |
| `brep.solid.draft` | Plane (rotation about neutral line), cylinder (to cone). Other surfaces refused via "no line branch" error. | Sign not guarded by pull (#3). Empty face list drafts all faces. | Only symmetry test (no oracle). |
| `brep.solid.offsetSolid` | Plane, cylinder, sphere, torus, cone exact; NURBS error-bounded. Round corners for non-planar solids. | Round requires `fillet_edges` on all two-face edges (#15). | Manifold oracle (`↔️original-solid-offset.test.ts`, `↔️original-axial-solid-offset.test.ts`). |
| `brep.solid.defeature` | Recognised rectangular stock with 1, 2 or 20 features only. | Ignores input geometry; returns regenerated box (#5). | Self-referential test. |
| `brep.intersect.section` | Plane vs solid, returns all faces. | Empty → error (not empty list). | Unit tests `✂️original-sections.rs`. |
| `brep.intersect.split` | Plane vs solid, both halves. | Requires exactly two halves. | Oracle test `✂️original-box-split.test.ts`. |
| `brep.intersect.curveCurve` / `curveSurface` | Analytic line/conic paths, sampled-Newton general path. | Output is polyline through unordered points (#2). Metadata dropped. | JSON fixtures (`🔣️line-conic-intersections.json`, `🔣️spatial-circle-intersections.json`) with a Rust oracle; no order/wire test. |
| `brep.intersect.surfaceSurface` | Plane pairs, plane/cylinder, plane/cone, plane/sphere, plane/torus, sphere/sphere, cylinder/cylinder, coaxial, general marching. | Empty → error; output named `wires`, holds curves (see §1). | Marching closed-loop unit tests (`🏄️…/🧪️tests`). |
| `brep.eval.curvePoint` / `curveTangent` / `curveDomain` / `curveCurvature` / `surfPoint` / `surfNormal` | Direct kernel evaluation. | No finiteness/domain check on operator path (#11). | Covered only through original-handle checks. |
| `brep.eval.curveClosestParameter` / `surfaceClosestUv` | Certified closest point with tolerance `1e-9` hard-coded. | Tolerance not user-controllable. | Unit tests in `🎯️…` files. |
| `brep.topology.explode` / `compound` / `shells` | Compound ↔ solids. Shells emitted one per shell. | Explode refuses non-compound (`🏷️…/🦀️.rs:98`). | `E/🧪️tests/🔬️unit/🟦️explode.test.ts`. |
| `brep.topology.label` / `deconstruct` | Label-based V/E/F/S and label selection. Labels checked for ambiguity and existence. | `errors` output always empty (#14). | `E/🧪️tests/🔬️unit/🔣️deconstruct.json`, `🟦️deconstruct.test.ts`. |

## 3. Fillet / chamfer / shell / offset: what is actually supported

- **Fillet (constant radius)**: convex edges between two planes, and the cap circle between a plane and a cylinder with its axis perpendicular to the cap. Vertices must be trihedral with either one blended edge or all three blended. The face closing a partially blended corner must be planar. Radius must be less than the minimum adjacent edge length, and less than the cap radius for cylinder caps. Faces with inner loops are refused (`B/🛠️operations/🎨️blend/🔪️face-surgery/🦀️.rs:111`).
- **Variable fillet**: a single plane/plane straight edge, linear radius, cone envelope. Refused on cylinder caps (`B/🛠️operations/🎨️blend/🩹️blend-patches/🦀️.rs:299`). The bug in #1 makes the operator unusable on solids with more than one edge.
- **Chamfer**: plane/plane (planar cut) and cylinder cap (cone frustum). Symmetric or asymmetric distances. Only the smaller distance is checked (#6).
- **Shell**: planar-only solids use Sharp offset. Non-planar solids use Round corners via `fillet_edges` (#4, #15). Open faces are supported. Faces that need holes or curved edge types are refused.
- **Offset**: closed-form for plane, cylinder, sphere, torus and cone. NURBS by control-point offset with bounded refinement. Sharp corners for planar-only solids; Round for others.
- **Draft**: planes and cylinders only. Other surfaces error. Sign depends on arbitrary line orientation (#3).
- **Defeature**: recognised rectangular stock only (#5).

## 4. Missing for a working parametric solid modeller

1. Tangent-chain propagation: selecting one edge should select its tangent-continuous chain.
2. Fillet and chamfer on curved faces: sphere, cone, torus and cylinder–cylinder edges, plus general rolling-ball and setback corners for valence ≥ 4.
3. Faces with holes and inner loops in blend and offset.
4. Hole, counterbore and countersink features, plus a general defeature (remove a feature from arbitrary input).
5. Draft with neutral curves or parting lines, and drafts of curved faces.
6. Geometric selection queries (by plane, radius, adjacency, tangency) that feed operators.
7. Per-operation tolerance inputs and reported achieved tolerance.
8. Cancellable, progress-reporting execution for every feature operator (#9).
9. Oracle tests for draft, defeature against input geometry, variable fillet on multi-edge solids, and intersection ordering or wire topology.

## 5. Test coverage

- Oracle: `manifold-3d` (a third-party library) is used as the oracle in extension tests for box fillet, rounded box, chamfer, oriented fillet, offset, shell (box and cylinder), retained defeature and axial offset. This matches the CLAUDE.md third-party rule.
- Not oracle-backed: draft (symmetry only), variable fillet (monotonicity only), defeature input handling (self-referential), intersection ordering and wire topology.
- Debug leftovers: `debug_plain_cylinder_volume` and `debug_offset_cylinder2` (`B/🛠️operations/↔️offset/🧪️tests/🔬️unit/🦀️.rs:7, 164`).

## 6. Method and limits

- Read the registration, operator wrappers, kernel trait, `*_sync` wrappers, operation-job dispatch, blend, offset, draft, intersect, evaluation and test files listed above.
- Not run: no build, no test, no Manifold comparison. Items marked **unverified** need a test to settle. Most urgent to confirm: #1 (single-edge variable fillet), #3 (draft sign), #4 (Round on inward shells against the cylinder-shell oracle), #10 (open-shell rim skip).
