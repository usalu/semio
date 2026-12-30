# Retained booleans: live tree vs patch stack

Read-only analysis, 2026-12-23 ~03:45. Nothing built or run. All claims are from reading code unless marked **(guess)**.

Short names: `AC` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/〰️analytic-curves`, `EXT` = its parent, `ENG` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine`, `BOOL` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean`, `RECIPE` = `ENG/🧠️native-registry/🏗️solid-transaction/🧮️boolean-recipe/🦀️.rs`, `NEXT` = this ticket's `generation3d-next/`.

## 1. What the retained path accepts today (live tree)

### fuse / cut / intersect

Dispatch `AC/🦀️.rs:443-458`, stepping `AC/🦀️.rs:1271-1296`.

1. Both inputs must be live, distinct solids (`ENG/🧠️native-registry/🔀️certified-boolean/🧭️operand-projection/🦀️.rs:37-45`).
2. An operand is usable only if it carries a constructor certificate that is (`ENG/🧠️native-registry/🔀️certified-boolean/🦀️.rs:41-50`): an analytic primitive (box, sphere, cylinder, cone, torus), an orthogonal cell solid, or a rectangular planar boundary (oriented box). Everything else is uncertified here: any solid registered by the direct path (`register_solid` stores no certificate, `ENG/🧠️native-registry/🧾️conversions-and-registry/🦀️.rs:61-63`), imports, and earlier curved retained results (bore, annular, spherical caps, circular prism, placed orthogonal, clipped box).
3. Accepted pairs (`RECIPE:158-255`, `:82-113`):

| Pair | fuse | cut (a−b) | intersect |
|---|---|---|---|
| axis box × axis box | if the result is one connected single shell | yes, if one connected single shell | yes, if one connected single shell |
| orthogonal cells × box/orthogonal | same rule | same rule | same rule |
| oriented box × oriented box/box primitive | containment, shared footprint, placed union, or separated (2 pieces) | footprint or skew difference, recess pieces | yes |
| sphere × sphere | concentric/contained, or crossing caps | contained, disjoint, shell, caps | contained, caps |
| cylinder × cylinder (parallel axes only) | contained, coaxial step, offset contained, equal-height crossing | contained (bore/trim), disjoint, through crossing | yes |
| box × cylinder (axis ±Z) | only when one contains the other radially and axially | containment trims, disjoint, bore (box − cylinder) | yes, also mixed side profiles |
| sphere × box | contained, or corner box | contained, disjoint, one plane or an opposing pair crossing | same |
| sphere × cylinder | contained only | contained, disjoint, cap clip | contained, disjoint, clip |
| sphere × torus | refused | concentric only | refused |
| any cone, any other torus pair | refused | refused | refused |

Details: exact conditions live in `RECIPE` and its sibling folders `🧱️box-cylinder`, `🥫️parallel-cylinders`, `🌗️sphere-box`, `🌐️sphere-cylinder` and `BOOL/🧱️certified-boundaries`. Disconnected results are published as a group only when an oriented box is involved (`RECIPE:142-156`), so two separated axis boxes cannot be fused. An empty result is an `InvalidValue` error, not an empty output (`BOOL/🧱️certified-boundaries/🦀️.rs:28-30`).

4. Refusal: an unsupported pair or uncertified operand goes to `BooleanPreparation`, which collects at most 128 face ids per operand one per step (`operand-projection/🦀️.rs:8-23, 72-103`) and then always fails with `original Boolean face acquisition completed; general face imprinting is not funded` (`AC/🦀️.rs:1276-1277`). Compound and sheet operands are refused (`Boolean operands must be live solids`).

### section, split, compoundCut

- **section** (`AC/🦀️.rs:532-545`, `ENG/🧠️native-registry/🪷️conic-face-publication/🦀️.rs:49-104`): a plane that misses gives an empty face list. Accepts box / oriented box / clipped box; uncertified or imported solids whose shells are planar (at most `MAX_SECTION_REGIONS` faces out); spherical caps; frustum; cylinder, cone, sphere primitive. Refuses torus, bore, annular, orthogonal, rounded, circular prism and curved uncertified solids.
- **split** (`AC/🦀️.rs:527-531`, `ENG/🧠️native-registry/🧊️solid-publication/🦀️.rs:270-286`, `…/🏗️solid-transaction/✂️plane-split/🦀️.rs:14-45`): box or rectangular planar boundary (any plane), cylinder and cone (plane perpendicular to the axis only, `📸️representation/🔖️contract/✂️axial-section/🦀️.rs:28-31`), sphere and one-disk spherical cap (plane parallel to closures). A plane that does not cut through is an error. Everything else is refused.
- **compoundCut** (`AC/🔪️compound-cut/🦀️.rs:16-55`): 1 or 2 tools; target and tools must be live axis-box primitives (`certified_box_bounds`, `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧠️session-core/🦀️.rs:460-465`); the result must be one connected orthogonal solid (`BOOL/🧱️certified-boundaries/🧱️orthogonal-boundary/🦀️.rs:124-150`). Three or more tools are refused.

### What the unapplied stack changes (`NEXT/apply-all.sh`; `applied.stamp` absent, so unapplied)

| Patch | Effect on booleans |
|---|---|
| `140-sheet-booleans` | Fuse/Cut/Intersect with a **compound or sheet** operand (value `kind` other than `solid`) run the kernel adapter (stepped, cancellable). Cut/intersect of a sheet against a solid trims it; union with a sheet, solid-minus-sheet and sheet-sheet refuse `boolean.sheet-operand`. Split accepts sheets and compounds, and **any certified refusal falls back to the kernel**, so split becomes general. |
| `97b`, `97e`, `97f`, `102`, `100` | Build and harden the kernel adapter that 140 uses (receipts, staged input copy/publication, grant proportional to size). Alone they do not add booleans. |
| `15`, `15b` | Direct engine only: tangential contacts, coincident spheres, whole-sphere fast path. |
| `16`, `16b` | Plane beside the solid: retained certified split returns the solid plus an empty compound. |
| `96` | Retained split/section miss notices. |

**Unchanged by the whole stack:** no patch touches `RECIPE` or `certified-boolean`; two **uncertified single solids** still end in "general face imprinting is not funded" (stated in `NEXT/140-sheet-booleans.md`; test `general_boolean_acquires_source_faces_before_the_unfunded_imprint_boundary`). Section and compoundCut acceptance is unchanged. 140 is not compiled or run.

## 2. Direct boolean: stages, location, stepping

| Stage | Where | Stepped? | Largest unbounded unit |
|---|---|---|---|
| fast paths (trivial, box) | `BOOL/⚡️fast-paths`, admitted by `boolean_job` `BOOL/⏳️resumable-boolean-job/🦀️.rs:498` | no | whole answer, including containment probes and solid copy |
| admission | `BooleanJob::new`, same file `:181` | no | both operand deep copies, coplanar facet merge, O(n·m) coincident-pair search, O(v²) weld table, whole-arena id snapshots |
| face-face intersection + imprint collection | `BOOL/🖇️imprint-face-pairs/🦀️.rs:26` | one face pair per unit (`:296` of the job) | one surface-surface intersection (marching for NURBS) |
| crossing split (between imprint and apply) | `split_crossing_pieces`, `imprint-face-pairs/🦀️.rs:276`, called at job `:298` | no, not even counted as a unit | all pending curves of both solids against each other |
| imprint apply | `BOOL/🧭️arrangement/🦀️.rs:540` `split_face`, job `:352, :370` | one face per unit | all chains on one face |
| classification | `BOOL/🏷️classification-and-coincidence`, job `ClassifyA/B` | one piece per unit | the first ClassifyA unit also runs O(pieces²) coincidence search (job `:380`); each piece ray-casts the whole other solid |
| assembly | `BOOL/🧵️stitch-and-cleanup/🦀️.rs:21`, job `:421` | **one unit** | lump separation, stitch, two operand removals, arena-wide orphan sweep, coplanar merge, reach set, validator planning |
| validate | job `:458`, `BodyValidationJob` | yes, per entity | one entity check |
| heal | not part of the boolean; `heal_solid` `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🧵️sew/🦀️.rs:144` | direct: no (the retained Heal operator has its own `SolidHealing` job) | whole solid |

Resumable layers:

- `BooleanJob::step_budgeted` (`:287`) is the unit-stepped engine. `BooleanJob::step` (`:157`), the funded receipt form, supports **only Validate** and refuses every other phase (`original boolean phase has no funded producer yet`).
- `BOOL/📏️aabb-math-and-stage` `BooleanStage`: one job unit per advance.
- `BOOL/⏱️jobs`: `SectionJob`, `SplitJob` (each a half-space box intersected through `BooleanStage`), `BooleanFoldJob` (compound cut, patterns). `Clip::admit` runs a whole `BooleanJob::new` inside one unit.
- `ENG/🔀️boolean-transform-and-copy/🦀️.rs:47-75` `boolean_job_sync` / `step_boolean_job_sync`; `boolean_sync` (`:33`) drives it to completion.
- `EXT/⏳️staged` is not a boolean stage: it wraps direct kernel calls in an operator job. `unionAll` does one whole `kernel.fuse` per step (`EXT/🍰️slicing/🦀️.rs:190-198`).

## 3. Is another machine working on retained booleans?

No evidence of it.

- `🗑️generated/replaced.log` (186 lines, last written 03:13) has no `analytic-curves`, `boolean` engine or `certified-boolean` path. Two related entries: `EXT/🧾️register-operators/🧮️booleans-transforms-and-solid-features/🦀️.rs` and `EXT/🏷️catalogue/🔣️.json` were replaced by another machine; nothing shows the change concerned retained booleans **(guess: operator or catalogue additions)**.
- mtimes: `AC/🦀️.rs` 12-22 21:42; newest file in `BOOL` 12-22 21:11; newest in `ENG` 12-22 22:29; newest in `EXT` 12-23 03:04 (catalogue).
- Untracked files exist (`BOOL/🚫️refusal`, `BOOL/🧪️tests/🔬️plane-cuts`, `EXT/⏳️staged`, `AC/🎯️hit-points`), all older than the times above and none funds a boolean.
- The only retained-boolean work found in this month's ticket folders is the local patch stack above.

## 4. Every operator of the Brep catalogue (live tree)

`🏷️catalogue/🔣️.json` has 187 entries; 6 are type schemas, not operators (`brep.{edge,face,geometry,mesh,shell,vertex}`). The 181 operators follow.

Path: **R** funded `OriginalGeometryJob` (`AC/🦀️.rs`; DWG and others without one are I); **M** `MeshOperatorJob` (`EXT/🥽️mesh/🧮️operator-core/🦀️.rs:984-1070`); **S** `Staged` job (`EXT/⏳️staged/🦀️.rs`), which is stepped and cancellable but calls the direct kernel, unfunded; **I** `OperatorPlanAdmission::immediate`, so the evaluator calls direct `evaluate` in one step (`🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🦀️.rs:197`).

Status: **full** = a job exists and accepts what direct accepts; **partly** = the job accepts a strict subset; **none** = no job. Refusal limits come from the planners in `ENG/🧠️native-registry` and `EXT/〰️analytic-curves/🦀️.rs:294-573`; entries marked **(guess)** were not traced to the end. "Patch" is what the unapplied `NEXT` stack changes; empty means unchanged.

Totals (live): **full 116** (R 29, M 59, S 28), **partly 60**, **none 5**.

| Operator | Path | Status | Retained path accepts | Refuses | Missing | Patch stack |
|---|---|---|---|---|---|---|
| `brep.bool.compoundCut` | R | partly | box target, 1–2 box tools, one connected result | ≥3 tools, non-box, disjoint result | general stepped fold (`BooleanFoldJob`) |  |
| `brep.bool.cut` | R | partly | certified pairs of section 1 | uncertified solids (incl. direct-path results), most curved pairs, compounds, sheets | funded face imprint/classify/stitch | 140: compound/sheet operands go to kernel; uncertified solid pairs unchanged |
| `brep.bool.fuse` | R | partly | certified pairs of section 1 | uncertified solids (incl. direct-path results), most curved pairs, compounds, sheets | funded face imprint/classify/stitch | 140: compound/sheet operands go to kernel; uncertified solid pairs unchanged |
| `brep.bool.intersect` | R | partly | certified pairs of section 1 | uncertified solids (incl. direct-path results), most curved pairs, compounds, sheets | funded face imprint/classify/stitch | 140: compound/sheet operands go to kernel; uncertified solid pairs unchanged |
| `brep.bool.unionAll` | S | full | what direct fuse accepts | what direct fuse refuses | each step is one unbounded `kernel.fuse`; output uncertified |  |
| `brep.brep` | R | full | geometry or list | — | — |  |
| `brep.curve.approximate` | R | partly | ≤8 samples | more samples | larger spline fit |  |
| `brep.curve.arc` | R | full | valid parameters | — | — |  |
| `brep.curve.circle` | R | full | valid parameters | — | — |  |
| `brep.curve.divide` | S | full | direct inputs | — | whole kernel call per step |  |
| `brep.curve.ellipse` | R | full | valid parameters | — | — |  |
| `brep.curve.frames` | S | full | direct inputs | — | whole kernel call per step |  |
| `brep.curve.helix` | R | partly | helices with a representable sample count | long helices | coarsening (direct fits long helices) | 97: notice; 97c: flat one-turn becomes a circle |
| `brep.curve.interpolate` | R | partly | ≤8 samples | more samples | larger spline fit |  |
| `brep.curve.join` | S | full | direct inputs | — | whole kernel call per step | 110–116: kernel trim/join reworked |
| `brep.curve.line` | R | full | valid parameters | — | — |  |
| `brep.curve.offset` | S | full | direct inputs | — | whole kernel call per step |  |
| `brep.curve.polygon` | R | full | 3–65536 sides | — | — |  |
| `brep.curve.polyline` | R | partly | 2–65537 points | longer lists | no point limit on direct | 97: repairs repeated points; limit stays |
| `brep.curve.project` | S | full | direct inputs | — | whole kernel call per step |  |
| `brep.curve.rectangle` | R | full | valid parameters | — | — |  |
| `brep.curve.trim` | S | full | direct inputs | — | whole kernel call per step | 110–116: kernel trim/join reworked |
| `brep.eval.curveClosestParameter` | R | partly | line, circle, ellipse, spline (degree 1–3, ≤32 controls, non-periodic) | larger or periodic splines, non-curves | general spline projection |  |
| `brep.eval.curveCurvature` | R | full | analytic and spline curves | unbounded / non-finite | — | 19: adjusts out-of-domain parameters |
| `brep.eval.curveDomain` | R | full | analytic and spline curves | unbounded / non-finite | — | 19: adjusts out-of-domain parameters |
| `brep.eval.curvePoint` | R | full | analytic and spline curves | unbounded / non-finite | — | 19: adjusts out-of-domain parameters |
| `brep.eval.curveTangent` | R | full | analytic and spline curves | unbounded / non-finite | — | 19: adjusts out-of-domain parameters |
| `brep.eval.surfNormal` | R | full | surface handles | — | — | 19: adjusts out-of-domain parameters |
| `brep.eval.surfPoint` | R | full | surface handles | — | — | 19: adjusts out-of-domain parameters |
| `brep.eval.surfaceClosestUv` | R | partly | plane, quadrics, torus, bounded splines **(guess on spline limits)** | other splines | general projection |  |
| `brep.intersect.contours` | S | full | direct inputs | — | whole section per step |  |
| `brep.intersect.curveCurve` | R | partly | lines, circles, ellipses | splines | spline curve intersection | 20: overlaps (retained still silent) |
| `brep.intersect.curveSurface` | R | partly | surface must be a plane; line, circle, ellipse, bounded spline | curved surfaces | quadric/spline surfaces |  |
| `brep.intersect.section` | R | partly | box family, planar-shell solids, caps, frustum, cylinder/cone/sphere | torus, bore, annular, orthogonal, rounded, curved uncertified | kernel section fallback | 96: miss notice; acceptance unchanged |
| `brep.intersect.sectionCurves` | S | full | direct inputs | — | whole section per step |  |
| `brep.intersect.split` | R | partly | box, cylinder/cone ⟂ axis, sphere, one-disk cap | everything else; plane beside solid | general split | 16b: beside → empty side; 140: any refusal → kernel, sheets and compounds → full |
| `brep.intersect.surfaceSurface` | R | partly | disjoint; plane–plane, plane–sphere, plane ⟂ cylinder | all other pairs | general SSI |  |
| `brep.io.exportDwg` | I | none | runs direct in one blocking step | — | retained job, progress, cancel |  |
| `brep.io.exportObj` | R | full | what the tessellator accepts **(guess)** | — | — |  |
| `brep.io.exportStep` | R | partly | one solid with certificate | uncertified solids (direct boolean, transform, imports), compounds | uncertified/compound writer | 02c/02d: compounds; 01: units |
| `brep.io.exportStl` | R | full | what the tessellator accepts **(guess)** | — | — |  |
| `brep.io.importDwg` | I | none | runs direct in one blocking step | — | retained job, progress, cancel |  |
| `brep.io.importObj` | R | full | finite nondegenerate manifold triangles **(guess: same as direct)** | — | — | 21: polygon OBJ repair (text step) |
| `brep.io.importStep` | R | partly | one manifold solid in the retained planar subset (triangle/quad, axis/box forms) | assemblies, curved, multi-solid | general STEP reader | 01, 02, 02b: units and up to 64 solids |
| `brep.io.importStl` | R | full | finite nondegenerate manifold triangles **(guess: same as direct)** | — | — | 21: polygon OBJ repair (text step) |
| `brep.measure.area` | R | partly | analytic primitives; planar faces/solids/compounds | curved uncertified solids | curved integration | 25: inside-out volume |
| `brep.measure.boundingBox` | R | partly | analytic or planar sources | curved uncertified | curved bounds |  |
| `brep.measure.centerOfMass` | R | partly | analytic primitives; planar faces/solids/compounds | curved uncertified solids | curved integration | 25: inside-out volume |
| `brep.measure.classify` | R | partly | certified solids and planar shells | curved uncertified | general classifier |  |
| `brep.measure.closestPoint` | R | partly | vertex, curve, edge, plane/analytic surface, planar face | solids without planar traversal, curved trimmed faces | boundary traversal |  |
| `brep.measure.distance` | R | partly | vertex–x, line–line, supported certified solid pairs | other pairs | general separation | 100/102: general distance search → full |
| `brep.measure.length` | R | partly | vertex, line, circle, full ellipse, wire of those **(guess for wires)** | other curves, faces/solids | original integration |  |
| `brep.measure.massProperties` | I | none | runs direct in one blocking step | — | retained job |  |
| `brep.measure.validate` | R | full | live geometry **(guess)** | — | — |  |
| `brep.measure.volume` | R | partly | analytic primitives; planar faces/solids/compounds | curved uncertified solids | curved integration | 25: inside-out volume |
| `brep.mesh.analyze` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.bevel` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.box` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.bridge` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.combine` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.cone` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.construct` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.cylinder` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.decimate` | M | full | same inputs as direct (one job implementation) | — | — | 09: clamps unreachable target |
| `brep.mesh.deleteFaces` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.difference` | M | full | two meshes, mesh-engine booleans (not the brep boolean) | — | — |  |
| `brep.mesh.dissolveEdges` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.dissolveVertices` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.exportGlb` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.exportJson` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.exportObj` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.exportStl` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.extrude` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.extrudeBoundary` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.fillHoles` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.flip` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.fromBrep` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.importGlb` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.importObj` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.importStl` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.inset` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.inspectEdge` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.inspectFace` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.inspectVertex` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.intersect` | M | full | two meshes, mesh-engine booleans (not the brep boolean) | — | — |  |
| `brep.mesh.knifeCut` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.loopCut` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.markSeams` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.mergeCoplanar` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.mergeVertices` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.mirror` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.moveProportional` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.moveVertices` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.orient` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.plane` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.recomputeNormals` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.rotate` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.rotateComponents` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.scale` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.scaleComponents` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.setShading` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.snapVertices` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.sphere` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.subdivide` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.toBrep` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.torus` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.transform` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.translate` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.translateComponents` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.triangulate` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.union` | M | full | two meshes, mesh-engine booleans (not the brep boolean) | — | — |  |
| `brep.mesh.unwrapUv` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.uvSphere` | M | full | same inputs as direct (one job implementation) | — | — |  |
| `brep.mesh.weld` | M | full | same inputs as direct (one job implementation) | — | — | 28: default tolerance |
| `brep.plane.construct` | S | full | direct inputs | — | — |  |
| `brep.plane.deconstruct` | S | full | direct inputs | — | — |  |
| `brep.plane.fromFace` | S | full | direct inputs | — | — |  |
| `brep.plane.fromPoints` | S | full | direct inputs | — | — |  |
| `brep.plane.offset` | S | full | direct inputs | — | — |  |
| `brep.plane.rotate` | S | full | direct inputs | — | — |  |
| `brep.prim3d.box` | R | full | valid dimensions | — | — |  |
| `brep.prim3d.boxOnPlane` | S | full | direct inputs | — | output is transformed without certificate **(guess)**, so funded operators may refuse it |  |
| `brep.prim3d.cone` | R | full | valid dimensions | — | — |  |
| `brep.prim3d.coneOnPlane` | S | full | direct inputs | — | output is transformed without certificate **(guess)**, so funded operators may refuse it |  |
| `brep.prim3d.convexHull` | R | partly | 4–16 points | more points | larger incremental hull |  |
| `brep.prim3d.cylinder` | R | full | valid dimensions | — | — |  |
| `brep.prim3d.cylinderOnPlane` | S | full | direct inputs | — | output is transformed without certificate **(guess)**, so funded operators may refuse it |  |
| `brep.prim3d.sphere` | R | full | valid dimensions | — | — |  |
| `brep.prim3d.sphereOnPlane` | S | full | direct inputs | — | output is transformed without certificate **(guess)**, so funded operators may refuse it |  |
| `brep.prim3d.torus` | R | full | valid dimensions | — | — |  |
| `brep.prim3d.torusOnPlane` | S | full | direct inputs | — | output is transformed without certificate **(guess)**, so funded operators may refuse it |  |
| `brep.select.facesByDirection` | S | full | direct inputs | — | — |  |
| `brep.select.largestFace` | S | full | direct inputs | — | — |  |
| `brep.solid.chamfer` | R | partly | box (chamfer also rectangular planar boundary) | other solids, oversized amounts | general blend | 97b: kernel fallback → full; 10, 14 adjust |
| `brep.solid.chamferAsymmetric` | I | none | runs direct in one blocking step | — | retained job (97b does not cover) |  |
| `brep.solid.chamferEdges` | R | partly | box, exactly 1 edge | other solids/counts | general blend | 97b → full; 120 tangent chain |
| `brep.solid.defeature` | R | partly | bore (1–2 faces) or rounded box (20 faces) from certified stock | any other feature; kernel-built results | general defeature |  |
| `brep.solid.draft` | R | partly | box, exactly 1 face | other solids/counts | general draft | 97b → full; 07 |
| `brep.solid.extrude` | R | partly | circle, Z-aligned rectangle, prism ≤32 line edges (faces: also one circular/rectangular opening **guess**) | curved or holed profiles beyond these | general extrusion | 27: in-plane sweep |
| `brep.solid.fillet` | R | partly | box (chamfer also rectangular planar boundary) | other solids, oversized amounts | general blend | 97b: kernel fallback → full; 10, 14 adjust |
| `brep.solid.filletEdges` | R | partly | box, 1–4 edges | other solids/counts | general blend | 97b → full; 120, 123 add options |
| `brep.solid.filletVariable` | I | none | runs direct in one blocking step | — | retained job (97b does not cover) |  |
| `brep.solid.offsetSolid` | R | partly | box, sphere, cylinder, cone, frustum, ring torus | other solids | general offset | 97b → full; 04, 17, 18 |
| `brep.solid.shell` | R | partly | box, oriented box, cylinder, sphere | other solids | general shell | 97b → full |
| `brep.surf.coons` | R | partly | 2–4 samples per boundary | larger boundaries | larger fit |  |
| `brep.surf.grid` | S | full | direct inputs | — | — |  |
| `brep.surf.nurbsGrid` | R | partly | 2–8 samples per direction | larger grids | larger fit |  |
| `brep.surf.offset` | R | partly | polygon face or circle/ellipse trim | curved or holed faces | general face offset |  |
| `brep.surf.planarFace` | R | partly | 3–65537 coplanar simple polygon | warped or self-crossing loops | snap/bilinear | 97b/97f: kernel fallback → full **(guess)** |
| `brep.surf.planarFaceWire` | R | partly | XY-parallel polygon or full circle/ellipse | other planes and wires | general face from wire |  |
| `brep.surf.plane` | R | full | origin and nonzero normal | — | — |  |
| `brep.surf.thicken` | R | partly | planar face with one circular or polygon boundary (or one certified opening) | curved faces | general thicken |  |
| `brep.sweep.extrude` | R | partly | circle, Z-aligned rectangle, prism ≤32 line edges (faces: also one circular/rectangular opening **guess**) | curved or holed profiles beyond these | general extrusion | 27: in-plane sweep |
| `brep.sweep.helical` | R | partly | circle face, pitch 0, one turn (makes a torus) | any real helix | helical sweep |  |
| `brep.sweep.loft` | R | partly | two translated line or coaxial circle profiles | other, >2 profiles | general loft |  |
| `brep.sweep.pipe` | R | partly | one straight line path; planar line or axial circle face (guide: line face only) | curved paths | general sweep | 27: path in profile plane |
| `brep.sweep.revolve` | R | partly | circular face clear of axis, or meridional rectangle | other profiles | general revolve |  |
| `brep.sweep.sweep` | R | partly | one straight line path; planar line or axial circle face (guide: line face only) | curved paths | general sweep | 27: path in profile plane |
| `brep.topology.compound` | R | full | 1–65536 solid roots | — | — |  |
| `brep.topology.edges` | S | full | direct inputs | — | — |  |
| `brep.topology.explode` | R | full | solid / compound / geometry | — | — |  |
| `brep.topology.faces` | S | full | direct inputs | — | — |  |
| `brep.topology.label` | R | full | solid / compound / geometry | — | — |  |
| `brep.topology.shells` | R | full | solid / compound / geometry | — | — |  |
| `brep.topology.vertices` | S | full | direct inputs | — | — |  |
| `brep.util.convertToNurbs` | R | partly | certified cuboid | other solids | general conversion |  |
| `brep.util.faceFromWire` | R | partly | polygon wire or full circle/ellipse | mixed-curve wires | general face from wire |  |
| `brep.util.heal` | R | partly | one solid; vertex repairs in one bounded publication **(guess: narrower than `heal_solid`)** | more repairs than the fixed buffer, non-solids | general heal |  |
| `brep.util.sew` | R | partly | exactly six faces of a cuboid | any other face set | general sew |  |
| `brep.util.vertex` | R | full | finite point | — | — |  |
| `brep.xform.circularPattern` | R | partly | primitive solids only, counts 1–4096 (≤4096 instances) | all other solids | general pattern |  |
| `brep.xform.copy` | R | partly | certified solid whose image stays certified; polygon face; line, conic, plane, quadric | uncertified solids, wires, shells, compounds, splines, vertices | funded topology copy | 22: non-uniform scale (direct) |
| `brep.xform.curveArray` | S | full | direct inputs | — | — |  |
| `brep.xform.gridPattern` | R | partly | primitive solids only, counts 1–4096 (≤4096 instances) | all other solids | general pattern |  |
| `brep.xform.linearPattern` | R | partly | primitive solids only, counts 1–4096 (≤4096 instances) | all other solids | general pattern |  |
| `brep.xform.mirror` | R | partly | certified solid whose image stays certified; polygon face; line, conic, plane, quadric | uncertified solids, wires, shells, compounds, splines, vertices | funded topology copy | 22: non-uniform scale (direct) |
| `brep.xform.orient` | S | full | direct inputs | — | — |  |
| `brep.xform.rotate` | R | partly | certified solid whose image stays certified; polygon face; line, conic, plane, quadric | uncertified solids, wires, shells, compounds, splines, vertices | funded topology copy | 22: non-uniform scale (direct) |
| `brep.xform.rotateAbout` | R | partly | certified solid whose image stays certified; polygon face; line, conic, plane, quadric | uncertified solids, wires, shells, compounds, splines, vertices | funded topology copy | 22: non-uniform scale (direct) |
| `brep.xform.scale` | R | partly | certified solid whose image stays certified; polygon face; line, conic, plane, quadric | uncertified solids, wires, shells, compounds, splines, vertices | funded topology copy | 22: non-uniform scale (direct) |
| `brep.xform.translate` | R | partly | certified solid whose image stays certified; polygon face; line, conic, plane, quadric | uncertified solids, wires, shells, compounds, splines, vertices | funded topology copy | 22: non-uniform scale (direct) |

Added by the stack and absent from the live catalogue: `brep.solid.hole`, `brep.solid.counterbore`, `brep.solid.countersink` (130; `Staged`), `brep.curve.split`, `brep.curve.extend` (112, 113).
