# 🔀 Engine audit: BRep booleans and transforms

Read-only audit. No build, test or cargo run. Every claim is from code read in this pass; items marked **unverified** were inferred, not observed at runtime.

Scope:
- Kernel: `🧰️framework/🔨️modules/🧊️3d/📐️brep` (`🛠️operations/🔀️boolean`, `🛠️operations/🔁️transform`, `⚙️engine/…`)
- Operators: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep` (`🔪️booleans-and-transforms`, `🧾️register-operators/🧮️booleans-transforms-and-solid-features`, `🧾️register-operators/🔍️intersection-and-evaluation-operators`, `〰️analytic-curves/…`)

Abbreviations: `B/` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/`, `E/` = `…/📐️brep/⚙️engine/`, `OP/` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/`.

## 1. Operator inventory

| Operator id | Declared in | Implementation | Output channel | Status |
|---|---|---|---|---|
| `brep.bool.fuse` | `OP/🧾…/🧮…/🦀️.rs:6-8` | `Fuse` (macro) → `kernel.boolean_sync(Unite)` (`OP/🔪…/🦀️.rs:14-26`) | `solid` (declared `FusedSolid`) | Implemented, general engine |
| `brep.bool.cut` | same, `:9-11` | `Cut` → `boolean_sync(Cut)` | `solid` | Implemented |
| `brep.bool.intersect` | same, `:12-22` | `Intersect` → `boolean_sync(Intersect)` | `solid` | Implemented |
| `brep.bool.compoundCut` | same, `:23-31` | `CompoundCut` → `kernel.compound_cut` → `BooleanFoldJob::compound_cut` (`B/⏱️jobs/🦀️.rs:272-279`) | `solid` | Implemented as fold; a separate box-only path exists (finding 12) |
| `brep.xform.translate` | `:35-45` | `Translate` → `translate_sync` | `geometryOut` | Implemented |
| `brep.xform.rotate` | `:46-56` | `Rotate` → `rotate_sync` (world origin) | `geometryOut` | Implemented |
| `brep.xform.rotateAbout` | `:57-72` | `RotateAbout` → `rotate_about_sync` | `geometryOut` | Implemented |
| `brep.xform.scale` | `:73-85` | `Scale` → `scale_axes_sync` (per-axis, nonzero factors) | `geometryOut` | Implemented (non-uniform degrades analytic surfaces, finding 11) |
| `brep.xform.mirror` | `:86-96` | `Mirror` → `mirror_sync` | `geometryOut` | Implemented, orientation handled |
| `brep.xform.copy` | `:97` | `CopyShape` → `copy_shape_sync` | `geometryOut` | Implemented, but rejects compound handles (finding 6) |
| `brep.xform.linearPattern` | `:98-110` | `LinearPattern` → `plan_pattern` → `BooleanFoldJob::pattern` | `compound` | Implemented, no direction check (finding 8) |
| `brep.xform.circularPattern` | `:111-122` | `CircularPattern` | `compound` | Implemented, identity on count ≤1 (finding 7) |
| `brep.xform.gridPattern` | `:123-140` | `GridPattern` | `compound` | Implemented, no direction check (finding 8) |
| `brep.intersect.section` | `🔍…/🦀️.rs:9-21` | `Section::evaluate` → `kernel.section` → `section_sync` → `SectionJob` (`Section` at `🧲…/🦀️.rs:104-121`) | `faces` list | Sync path returns at most one face (finding 2) |
| `brep.intersect.split` | `🔍…/🦀️.rs:23-35` | `Split::evaluate` → `kernel.split` → `split_sync` → `SplitJob` (`Split` at `🧲…:125-138`) | `positive`/`negative` | Two implementations with different semantics (findings 3, 4) |

Retained (job) path: operators declared with `retained_geometry_job!` / the trailing ident in `geo_operation!` are admitted through `OriginalGeometryJob` (`OP/🦀️.rs:153-160`). Booleans and transforms therefore have a plan/step path in addition to `evaluate`. Which of the two runs in production is **unverified** by this pass; both were read.

Output-channel naming is consistent: `produced_channel_id("geometry")` yields `geometryOut` (`🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📔️registry/🦀️.rs:244-246`), which matches the `geometryOut` literal in `geo_operation!`. `out_compound` → `compound` matches the pattern macros.

## 2. Boolean surface-pair support

Boolean engine (`B/🦀️.rs` header, `B/🖇️imprint-face-pairs/🦀️.rs:29`) gets every face-pair intersection from `intersect_surface_surface` (`💡️queries/✂️intersect/🏄️surface-surface/🦀️.rs:66-80`):

| Pair | Route | Quality |
|---|---|---|
| plane × plane | `plane_plane` | exact |
| plane × cylinder / cone / sphere | `plane_cylinder` / `plane_cone` / `plane_sphere` | analytic (may return `Tangent`) |
| plane × torus | `plane_torus` | analytic, infallible signature |
| sphere × sphere | `sphere_sphere` | analytic |
| cylinder × cylinder | `cylinder_cylinder` (`🌀️conics-coaxial-and-cylinders`) | analytic, parallel and general |
| {cyl, cone, sphere, torus} × same set | `coaxial_case`, else `general_marching` (`:77-79`) | closed form only when coaxial; otherwise numerical marching |
| anything with NURBS | `general_marching` (`:80`) | numerical |

Curve × surface (`💡️queries/✂️intersect/➿️curve-surface/🦀️.rs:46-53`): line × plane / sphere / cylinder / cone analytic; circle × sphere analytic; everything else `intersect_general`.

Fast paths (`B/⚡️fast-paths/🦀️.rs`): disjoint (gap ≥ tol), full containment verified by point probes (`:20-70`), and exact axis-box union/intersection only (`:102-150`). `Cut` on boxes always goes to the general engine.

Not supported by the boolean engine: sheet/open-shell operands (the operators require `solid_id`, `E/🔀️boolean-transform-and-copy/🦀️.rs:26-27`), compound or pattern handles, and any curve-curve case that the imprint cannot chain into a closed loop (refused as `BooleanError`, per `B/🦀️.rs` header).

## 3. Findings

Severity: **WR** = wrong-result, **MP** = missing-promised, **MU** = missing-useful.

### F1 — WR — SSI failure silently drops a face pair
`B/🖇️imprint-face-pairs/🦀️.rs:29`: `let Ok(curves) = intersect_surface_surface(sa, &sb, tol) else { return Ok(()) };`. Any `IntersectError` (`Tangent`, `Degenerate`, `NonFinite`, `InvalidTolerance`) makes the pair be treated as non-intersecting. The result is an unimprinted, possibly mis-classified solid that still passes validation. The tangent cases the boolean header claims to support (the `sphere-cylinder-tangent-circle` case in the differential fixture, `B/🧪️tests/🧫️fixtures/differential-matrix/🔣️.json`) are exactly where this fires. Whether that fixture hits the `Err` branch is **unverified**.
**Fix:** propagate `Err` as a `BooleanError` refusal; only `Ok(vec![])` means "no intersection".

### F2 — WR — Synchronous section returns at most one face
`B/⏱️jobs/🦀️.rs:83`: `StageStep::Done(StageOutput::Faces(vec![face]))`. The job builds one planar face from in-plane points. A section with two disjoint regions (e.g. a plane through a torus or a hollow solid) loses all but one region. `Section::evaluate` (`OP/🧲…/🦀️.rs:106-118`) returns that as the full result without error. The retained path does handle multi-region sections (`🦀️.rs:536`, `SectionPlan::Regions`), so the two paths disagree.
**Fix:** either emit all regions in the sync job or route `section_sync` through the retained planner and drop the one-face job.

### F3 — WR — Sync split falls back to convex hulls of vertices
`B/⏱️jobs/🦀️.rs:215-220`: when either tessellated side has no triangles, `hull_only` is set and each side is rebuilt from `vertices.filter(|p| dot ≥ -tol)` as a convex hull. For a non-convex solid this returns the hull of the side's vertices, which is a superset of the true half. The triangle-centroid classification (`classify`) is also approximate. The kernel design note `📓️explore-modeling-ops.md` already calls this "hull fallback"; this pass confirms it in code.
**Fix:** delete the hull fallback; split exactly through the imprint engine, or refuse.

### F4 — MP — Retained Split refuses any uncertified solid
`OP/〰️analytic-curves/🦀️.rs:526` calls `plan_plane_split`, which requires `preview_provenance` (`E/🧠️native-registry/🧊️solid-publication/🦀️.rs:270-277`), and otherwise returns `UnsupportedOwner` ("requires a certified analytic or box-derived solid"). `SolidProvenance::split_by_plane` (`E/🧠️native-registry/🏗️solid-transaction/✂️plane-split/🦀️.rs:38-45`) accepts only `Primitive` and `PlanarBoundary(Some)`. So splitting a boolean result, a fillet result or an offset solid is refused on this path, while the sync path (F3) silently approximates it.
**Fix:** one exact split for every solid, built on the imprint engine (`B/🦀️.rs` already has `imprint` + `classify`).

### F5 — MU — Section of curved solids is limited to certified provenance
`E/🧠️native-registry/🪷️conic-face-publication/🦀️.rs:49-80`: sections are served from `box_section`, `planar_section` (which needs planar shells only, `💡️queries/✂️planar-section/🦀️.rs:115`), spherical strips, and cone/cylinder profiles. A plane through a sphere, a torus, or a boolean result with curved faces ends in `unsupported` (`:56-79`). The boolean header states this as documented gap (`B/🦀️.rs:100`).
**Fix:** section each face through `intersect_surface_surface` and build wires from the curves (the imprint machinery already does this).

### F6 — MU — Patterns and compounds cannot feed transforms, copy, booleans, or split
`E/🔀️boolean-transform-and-copy/🦀️.rs:77-105` (`transform_shape_sync`) dispatches only to solid, shell, face, wire, curve and surface. A `Compound` handle, which pattern operators produce (`E/📐️solid-pattern/🦀️.rs` `Entity::Compound`), falls through to `BrepError::InvalidInput` at `:105`. Consequently `translate`, `rotate`, `scale`, `mirror`, `copy` and every boolean on a pattern result fail. The doc comment at `:74-75` says compounds are "out of this ticket's scope".
**Fix:** map each member of the compound and return a new compound.

### F7 — WR — Pattern identity admission returns the input handle; zero and negative counts are silent
- `E/⏱️operation-jobs/🦀️.rs:458-460`: for `count ≤ 1` the operation returns `Answered(vec![shape.clone()])`, i.e. the input handle itself, as the output of a `compound` channel. The output aliases the input and is not a compound.
- `OP/🔪️booleans-and-transforms/🦀️.rs:60-70`: `read_channel_number(i,"count")? as usize`. Negative, NaN and sub-1 values saturate to 0 and are then treated as identity; fractions truncate (2.9 → 2). No error is raised.
**Fix:** require an integer count ≥ 1 (refuse otherwise) and always return a new compound, even for one instance.

### F8 — WR — Zero direction is not rejected for linear and grid patterns
`E/⏱️operation-jobs/🦀️.rs:374-382` (linear) and `:394-405` (grid) only check finiteness (`require_finite_vector`). A zero direction yields zero offsets, so every instance coincides and the fold unites identical copies. `Affine3::mirror` and `from_axis_angle` silently fall back to `Vec3::Z` on zero input (`🔢️matrix/🦀️.rs:55, 296`); the circular pattern and the transform entry points guard with `require_direction`, the linear and grid patterns do not.
**Fix:** `require_direction` on `direction`, `dirX` and `dirY`; remove the `unwrap_or(Vec3::Z)` fallbacks in favour of the guard.

### F9 — MP — Hard-coded absolute tolerance, not exposed to operators
`E/🔀️boolean-transform-and-copy/🦀️.rs:11, 18, 41` (fuse, cut, boolean job): `1e-6`. `E/⏱️operation-jobs/🦀️.rs:28`: `KERNEL_TOLERANCE = 1e-6`. `B/⚡️fast-paths/🦀️.rs:166-167`: box test `|v − bv| ≤ 1e-6` absolute on volume. None of `brep.bool.*`, `brep.intersect.section|split` or the transforms declares a tolerance channel; only `curveCurve` has one (`🔍…/🦀️.rs:44`).
For a model in metres the 1e-6 is a micron; for a model in micrometres it is a metre. Results depend on units.
**Fix:** a scale-relative tolerance (a fraction of the bounding-box diagonal) with an optional operator channel.

### F10 — MU — Non-uniform scale degrades analytic surfaces to NURBS with a 1e6 sentinel
Kernel representation: `📸️representation/🏄️surface/🦀️.rs:454-470`: a non-similarity map on a cylinder, cone or sphere goes through `revolve_to_nurbs` with `PRACTICAL_UNBOUNDED_EXTENT = 1.0e6` (`:326`). `➰️curve/🦀️.rs:509-511, 525-528`: a non-similarity circle or ellipse goes through `transformed_via_nurbs`, which calls `expect("valid rational conic interval")` (a panic path). After a non-uniform `Scale`, booleans on those faces lose the analytic route and fall to numerical marching (§2), with the 1e6 sentinel as the bounding extent.
**Fix:** keep an elliptic-cylinder / elliptic-cone representation, or refuse non-uniform scale on analytic faces with a clear message; replace the `expect` with a refusal.

### F11 — MU — Empty boolean results are errors, not values
`B/⚡️fast-paths/🦀️.rs:26-31` (disjoint intersect), `:42-46` (cut of a contained operand), `:111-115` (empty box intersection) return `BooleanError::EmptyResult`. The operator then surfaces an evaluation error, so an expression such as `cut(a, b)` where `b` removes all of `a` cannot compose.
**Fix:** a first-class empty-solid result (or an explicit `empty` channel value).

### F12 — MU — Dead box-only compound-cut path
`OP/〰️analytic-curves/🔪️compound-cut/🦀️.rs:7-25` (`CompoundCutDraft`, 1–2 certified boxes) is reachable only through `GeometryOperation::CompoundCut` (`OP/〰️analytic-curves/🦀️.rs:116, 439`). The extension scan found no constructor of that variant (`grep CompoundCut` in `OP`), so the operator `brep.bool.compoundCut` always uses the general fold (`OP/🔪️booleans-and-transforms/🦀️.rs:30-45`). **Unverified** beyond the extension scan.
**Fix:** delete the draft or wire it for ≤2 certified boxes with a test that proves it matches the fold.

### F13 — MP — Oracle covers fuse, cut and intersect only
The third-party oracle is `manifold-3d` (`B/🧪️tests/🔬️differential/🟦️.ts`, 258 cases in `B/🧪️tests/🧫️fixtures/differential-matrix/🔣️.json`; Rust side `B/🧪️tests/🔬️differential/🦀️.rs:141-175`). Its cases are sphere, box, cylinder, cone and torus pairs plus a tangent-circle case. Transforms, patterns, split and section have no oracle. The repeated-subtract fixture adds a second oracle case.
**Fix:** add oracle cases for mirror with negative scale, linear and circular pattern volume, and split/section area.

### F14 — MP — Test gaps for degenerate inputs
- Identical solids (distinct handles, same geometry): **0** test files mention "identical".
- Zero or negative pattern counts: 1 file mentions `count: 0`.
- Pattern tests: 1 file each for linear, circular and grid. Compound cut: 2 files.
- Touching (face contact) and tangent: covered in the differential and `touch`/`tangent` mentions (4 and 22 files, mostly unrelated).
- Mirror and negative scale: covered (22 files mention mirror), mostly in oriented-box shell tests. Positive: `E/🔀️…/🦀️.rs` face flip on reflection (`📸️…/🔁️transform/🦀️.rs:170, 287-303`).
**Fix:** add language-agnostic fixtures (identical, zero-count, zero-direction, touching-face, mirror-of-cut) and run them against the oracle.

### F15 — MU — Cancellation is only on the job path
`B/⏳️resumable-boolean-job/🦀️.rs` has `BooleanJob::cancel` and budgeted `step`. The synchronous entry points `E/🔀️boolean-transform-and-copy/🦀️.rs:24-31` (`boolean_sync`, `run_to_completion`) and `Fuse::evaluate` (`OP/🔪…/🦀️.rs:14-19`) cannot be cancelled. Cancellation of the job path also leaves the imprints in the working copies (`B/⏳…/🦀️.rs` doc, "🚧️"), which is acceptable but not reported to the user.
**Fix:** route every boolean evaluate through the job path with progress; keep `boolean_sync` only for tests.

## 4. Verified as correct (no finding)

- Mirror and negative-determinant scale flip face orientation: `🔁️transform/🦀️.rs:170` and `:287-303`; `Affine3::mirror` at `🔢️matrix/🦀️.rs:295-301`.
- Scale factors must be finite and nonzero: `E/🔀️…/🦀️.rs:131-134`.
- Mesh boolean is not on any operator path: `B/🦀️.rs:154` is `pub` only; the contract comment at `📸️representation/🔖️contract/🦀️.rs:430` says `boolean_solid` and `compound_cut` never call `boolean_solid_mesh_preview`.
- Boolean operands are read-only: `B/⏳…/🦀️.rs` `BooleanJob::new` deep-copies both operands (lines 498-520 of that file and the doc above `new`).
- Identical handle inputs are refused: `B/⏳…/🦀️.rs:502-504`.
- Output channel names are consistent with the register (`out_solid` → `solid`, `out_compound` → `compound`, `out_geometry_result` → `geometryOut`).

## 5. What a working parametric solid modeller still needs (from this area)

1. **Compound and assembly transforms** (F6): patterns and assemblies must be first-class inputs to transforms and booleans.
2. **One exact section and split** on the imprint engine (F2, F3, F4, F5), with multi-region output and no hull or triangle fallback.
3. **Non-raising SSI results** (F1): tangency must become a typed, user-visible refusal or a handled case.
4. **Scale-relative tolerances** on every operator (F9) and a units-independent test matrix.
5. **Analytic transforms under non-uniform scale** (F10): elliptic cylinders, cones and tori, or an explicit refusal.
6. **Empty results as values** (F11).
7. **Sheet and open-shell booleans**, which the operators currently refuse.
8. **Oracle coverage for every operator**, not only the three booleans (F13).

## 6. Summary

- Operators in scope: 15 (4 boolean, 9 transform and pattern, 2 section/split), all with an implementation path in code.
- Refusal surfaces: the boolean refuses compound and sheet operands and SSI-tangent cases silently (F1); section and split refuse uncertified solids or curved faces (F4, F5); transforms refuse compounds (F6); patterns accept zero and negative counts silently (F7).
- Tolerances: all hard-coded at 1e-6 absolute (F9).
- Oracle: manifold-3d for booleans only (F13).
- Mesh booleans: not on any operator path (verified).
- Not run: no build, no tests. All "verified" items are from source reading.
