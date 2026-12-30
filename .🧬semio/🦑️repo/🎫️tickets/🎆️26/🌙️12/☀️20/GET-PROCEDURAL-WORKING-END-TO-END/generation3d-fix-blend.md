# 🎨️ BLEND and DEFEATURE fixes (nothing Rust is compiled or run)

`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`,
`G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## 1. Findings

| Finding | Verdict | Evidence and action |
|---|---|---|
| Features #1 variable fillet blends the first edge | confirmed | `FilletVariable` arm took `all_edges(..).first()`. Flow operator now has an `edges` input and blends every selected edge or refuses. The `BrepOperation` path (generation3d widget) still takes the first edge until diff A is applied. |
| Features #5 defeature ignores its input | rejected | `restored_box` certifies the whole input boundary (`certify_bore_stock`, `published_bore_stock`, `rounded_box_proof::certify`: surfaces, pcurves, curves, vertices) and derives the box from it, else refuses. It is recognition-only, as its summary says. Nothing changed. |
| Features #6 chamfer `min(d1,d2)`, NaN passes | confirmed | Also variable fillet (`r0 <= 0.0` passes NaN). Both amounts are now required finite and positive; a too-long distance on either side is refused by the reversed-edge check. The `min` pre-check stays, because `max` against the shortest adjacent edge would refuse valid asymmetric chamfers. |
| Found while fixing #6 | confirmed by reading | `trim_patch` swapped run ends unconditionally, so blends wider than half a face (box 2×2×0.5, all edges r=0.4) built crossed geometry. Now refused (`blend.blends-overlap`). |
| Features #7 inner loops refused | confirmed, implemented | Hole loops are carried over when a clearance proof holds (`🕳️hole-clearance`). Refused: blending a hole rim, a hole or pocket reaching the blended region (blind bores from the far side included), sphere, torus or NURBS hole faces, solids with cavities (their void faces used to be merged into the outer shell). |
| Features #9 cancel and progress | confirmed, partly | `filletVariable` and `chamferAsymmetric` are immediate operators; the retained path is `GeometryOperation` in `E/〰️analytic-curves` (not owned), which serves certified boxes only. New `Brep::variable_fillet_job_sync` returns a stepped, cancellable job; the flow operator still drives it synchronously. |
| Features #12 hole or counterbore | not done | Needs `E/🦀️.rs`, the quality table in `B/📸️representation/🔖️contract`, terminology and catalogue in generation3d. Not feasible inside the owned paths. |
| Booleans #6 pattern identity returns the input | confirmed (kernel path) | Count ≤ 1 now runs a one-unit job and answers a new one-member compound. The flow retained path already publishes a compound. |
| Booleans #7 zero direction | confirmed (kernel path) | `require_direction` on `direction`, `dirX`, `dirY` in both job files. The retained recipe is not owned: diff C. |
| Booleans #4 retained split refuses uncertified solids | confirmed, kept | No exact general split exists for this publication path; the typed refusal stays. |

Refusals follow `OffsetRefusal`: `BlendRefusal` has a stable code and English and German text; generation3d wraps kernel errors in its localized fault. The zero-direction message is the existing English `require_direction` one inside that wrapper.

## 2. Files

- `B/🛠️operations/🎨️blend`: `🦀️.rs`, `⏱️blend-job`, `🔪️face-surgery`, `✅️blend-validation-and-geometry`, `🩹️blend-patches` (equal radii give a cylinder), unit test (slice signature), new `🚫️refusal/🦀️.rs`, new `🕳️hole-clearance/🦀️.rs`.
- `B/⚙️engine/⏱️operation-jobs/🦀️.rs`, `B/⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs`.
- New: `B/⚙️engine/⏱️operation-jobs/🧪️tests/⚖️blend-law/🦀️.rs` and `🟦️.test.ts`, `…/🧪️tests/🧫️fixtures/🎨️blend-law/🔣️.json`.
- `E/🧾️register-operators/🧮️booleans-transforms-and-solid-features/🦀️.rs`, `E/🧩️component/🔣️.json` (edges channel and summary in all four manifests).
- `G/🧬️schema/🗂️catalogue/🔣️brep-feature.json` (fillet description only).

`E/🧩️component/🛂️.descriptor.semio` is generated and was not regenerated.

## 3. Tests

**No test ran, so there are no run ids.** The one local `test-file` command waited for the shared run lock and was cancelled without output when the coordinator told me to finish. I made no `repo fleet run` call.

TypeScript files that still need a verdict (manifold-3d oracle):

- `B/⚙️engine/⏱️operation-jobs/🧪️tests/⚖️blend-law/🟦️.test.ts` (new, never run; the fixture volumes are closed-form values it has to confirm)
- `E/🧪️tests/🔬️unit/🧹️retained-defeature.test.ts` (unchanged, evidence for #5)
- `E/🥽️mesh/🧪️tests/🔬️unit/🟦️.ts` and `E/🧪️tests/🔬️extension-guest-standalone/🟦️.ts` (read the edited `🧩️component/🔣️.json`)

## 4. Still needs a compile and test verdict

| Cargo package | What to run |
|---|---|
| `semio-framework-3d-brep-offset` | blend unit tests, `⚖️law` |
| `semio-framework-3d-brep-engine` | `blend_law_tests` (3 tests). Boolean-output topology in the hole cases is the least certain part. |
| `semio-framework-3d-brep-native-registry` | build |
| `semio-framework-3d-brep-engine-tests` | operation jobs; `single_instance_patterns_answer_immediately` FAILS until diff B |
| `semio-framework-3d-brep-engine-unit-tests` | build (mounts the operation-jobs unit tests) |
| flow brep extension (`E/📦️packages`) | build, `packaged_widget_descriptor_matches_live_registration`. Until diff A, `FilletVariable` in `E/🧲️…` is never constructed (dead-code warning, fails `clippy -D warnings`). |

## 5. Diffs for folders I do not own

### A. Edge selection on `BrepOperation::FilletVariable` (apply all together)

```diff
--- B/⚙️engine/🧬️kernel-contract/🧭️operation/🦀️.rs
-    FilletVariable { shape: GeometryHandle, radius_start: f64, radius_end: f64 },
+    FilletVariable { shape: GeometryHandle, edges: Vec<GeometryHandle>, radius_start: f64, radius_end: f64 },
--- B/⚙️engine/🧬️kernel-contract/🦀️.rs
-    fn fillet_variable(&mut self, shape: &GeometryHandle, radius_start: f64, radius_end: f64) -> Result<GeometryHandle, BrepError>;
+    fn fillet_variable(&mut self, shape: &GeometryHandle, edges: &[GeometryHandle], radius_start: f64, radius_end: f64) -> Result<GeometryHandle, BrepError>;
--- B/⚙️engine/🔌️brep-kernel-implementation/🦀️.rs
-    fn fillet_variable(&mut self, shape: &GeometryHandle, radius_start: f64, radius_end: f64) -> Result<GeometryHandle, BrepError> {
-        self.fillet_variable_sync(shape, radius_start, radius_end)
+    fn fillet_variable(&mut self, shape: &GeometryHandle, edges: &[GeometryHandle], radius_start: f64, radius_end: f64) -> Result<GeometryHandle, BrepError> {
+        self.fillet_variable_sync(shape, edges, radius_start, radius_end)
--- B/⚙️engine/⏱️operation-jobs/🦀️.rs (owned; same arm in native-registry with `self.` for `self.native.`)
-            BrepOperation::FilletVariable { shape, radius_start, radius_end } => {
+            BrepOperation::FilletVariable { shape, edges, radius_start, radius_end } => {
                 let solid = self.native.solid_id(shape)?;
+                let selected = self.scoped_solid_edges(solid, edges)?;
                 let x = self.extraction(&[shape])?;
-                let solid = x.solid(solid)?;
-                let edge = *all_edges(&x.body, solid).first().ok_or_else(|| BrepError::InvalidInput("no edges".into()))?;
-                let stage = kernel(BlendJob::variable_fillet(&x.body, solid, &[edge], *radius_start, *radius_end))?;
+                let stage = kernel(BlendJob::variable_fillet(&x.body, x.solid(solid)?, &x.edges(&selected)?, *radius_start, *radius_end))?;
                 Ok(Planned { extraction: x, stage: Box::new(stage) })
             }
```
In the engine file also delete `variable_fillet_job_sync` and `fillet_variable_edges_sync`, and replace `fillet_variable_sync` by
```rust
    pub fn fillet_variable_sync(&mut self, shape: &GeometryHandle, edges: &[GeometryHandle], radius_start: f64, radius_end: f64) -> Result<GeometryHandle, BrepError> {
        self.run_single(BrepOperation::FilletVariable { shape: shape.clone(), edges: edges.to_vec(), radius_start, radius_end })
    }
```
In the owned register file and in `⚖️blend-law/🦀️.rs` rename `fillet_variable_edges_sync` to `fillet_variable_sync`.

```diff
--- E/🧲️features-intersect-evaluate-and-topology/🦀️.rs
-geo_operation!(FilletVariable, "solid", |k, i| k.fillet_variable(&read_geometry(i, "geometry")?, read_channel_number(i, "radiusStart")?, read_channel_number(i, "radiusEnd")?,));
--- E/🦀️.rs
-use features_intersect_evaluate_and_topology::{Chamfer, ChamferAsymmetric, CurveCurvature, CurvePoint, CurveTangent, Fillet, FilletVariable, OffsetSolid, SurfaceNormal, SurfacePoint};
+use features_intersect_evaluate_and_topology::{Chamfer, ChamferAsymmetric, CurveCurvature, CurvePoint, CurveTangent, Fillet, OffsetSolid, SurfaceNormal, SurfacePoint};
--- G/🧬️schema/💡️inferences/📐️geometry/🛠️brep-feature/🦀️.rs
 fn fillet_variable(kind: &Kind, inputs: WidgetInputs) -> Box<dyn WidgetJob> {
-    feature(kind, &inputs, "shape", |inputs| Ok((inputs.number("radiusStart")?, inputs.number("radiusEnd")?)), |work, (radius_start, radius_end)| Ok(BrepOperation::FilletVariable { shape: work.handle(0)?, radius_start, radius_end }))
+    feature(kind, &inputs, "shape", |inputs| Ok((inputs.number("radiusStart")?, inputs.number("radiusEnd")?, selected(inputs, "edges")?)), |work, (radius_start, radius_end, edges)| {
+        let edges = work.pick(0, &edges, SelectionKind::Edge, "edges")?;
+        Ok(BrepOperation::FilletVariable { shape: work.handle(0)?, edges, radius_start, radius_end })
+    })
 }
--- B/⚙️engine/🧪️tests/⏱️operation-jobs/🦀️.rs
-            "filletVariable" => BrepOperation::FilletVariable { shape: self.one("shape"), radius_start: number(op, "radiusStart"), radius_end: number(op, "radiusEnd") },
+            "filletVariable" => BrepOperation::FilletVariable { shape: self.one("shape"), edges: self.edges(&op["edges"]), radius_start: number(op, "radiusStart"), radius_end: number(op, "radiusEnd") },
-            "filletVariable" => single(self.kernel.fillet_variable_sync(&self.one("shape"), number(op, "radiusStart"), number(op, "radiusEnd"))),
+            "filletVariable" => {
+                let edges = self.edges(&op["edges"]);
+                single(self.kernel.fillet_variable_sync(&self.one("shape"), &edges, number(op, "radiusStart"), number(op, "radiusEnd")))
+            }
--- B/⚙️engine/🧪️tests/🧫️fixtures/⏱️operation-jobs/🔣️.json
-"id": "fillet-variable-box-first-edge", "operation": {"kind": "filletVariable",
+"id": "fillet-variable-box-edge-0", "operation": {"kind": "filletVariable", "edges": [0],
```
Catalogue `G/🧬️schema/🗂️catalogue/🔣️brep-feature.json`, kind `brep.feature.filletVariable`: description `Rounds the selected edges, which share no corner, with a radius that changes from a start to an end value.` / `Rundet die ausgewählten Kanten ohne gemeinsame Ecke mit einem Radius, der von einem Anfangs- zu einem Endwert wechselt.`; add the `edges` input and edge `pick` entry exactly as in `brep.feature.filletEdges`. The geometry fixture case "variable fillet ramps along the first edge" then needs an `edges` selection.

### B. `B/⚙️engine/🧪️tests/⏱️operation-jobs/🦀️.rs`, `single_instance_patterns_answer_immediately`

```diff
         match kernel.operation_job_sync(operation).unwrap() {
-            BrepOperationAdmission::Answered(handles) => assert_eq!(handles, vec![shape.clone()]),
-            BrepOperationAdmission::Job(_) => panic!("an identity pattern needs no job"),
+            BrepOperationAdmission::Answered(_) => panic!("a one-instance pattern is a new compound"),
+            BrepOperationAdmission::Job(mut job) => {
+                let BrepOperationStep::Ready(handles) = kernel.step_operation_job_sync(&mut job, usize::MAX).unwrap() else { panic!("one unit completes it") };
+                assert_ne!(handles[0], shape);
+                assert_eq!(kernel.kind_sync(&handles[0]).unwrap(), GeometryKind::Compound);
+            }
         }
```
Delete the trailing `assert_eq!(snapshot(&kernel), before);` there. `BrepOperationAdmission::Answered` is now never constructed; removing it also means editing `G/…/⏱️phased-job/🦀️.rs` and this test.

### C. `B/📸️representation/🔖️contract/📐️pattern-placement/🦀️.rs`, `grid`

```diff
         let column = Vec3::from_array(y) * sy;
+        if Vec3::from_array(x).norm() <= Tol::DEFAULT.value() || (ny > 1 && Vec3::from_array(y).norm() <= Tol::DEFAULT.value()) { return Err(invalid()); }
```
`ny > 1` because `linear` passes a zero `y`.
