# 🧊️ 3D kernel: gaps to production, ranked (2026-12-23 evening)

**Everything here is read from code, none of it executed.** "Live" = the tree with stack A. "B" = closed or changed by the unlanded stack B. Lines were checked in the compiled files (superseded copies of 44 files were removed on 23 Dec; reports that cited them were corrected).

`B/` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/`, `F/` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/`, `STEP/` = the ap214 geometry folder of the step artifact.

## 1. Wrong or silently altered results

| # | Gap | Evidence | Fix | State |
|---|---|---|---|---|
| 1.1 | Variable fillet takes the smaller radius at a shared corner and the flow operator drops the notice | `B/⚙️engine/⏱️operation-jobs/🦀️.rs:786` (`run_single` discards notices), `F/🛠️operators/🧲️features-intersect-evaluate-and-topology/🦀️.rs:466` | run through the noticed path | open |
| 1.2 | Tessellation adjustments (coarser mesh than asked, unconverged faces) never reach the user: export, tessellate, `fromBrep` | no use of `TessellationAdjustment` anywhere in `F/`; `B/💡️queries/🧩tessellation/🧊️face-meshing/🦀️.rs:40` | forward as notices with achieved deflection | open |
| 1.2b | Preview `tessellate` drops tessellation notices; STL/OBJ export from the generation3d editor reads preview meshes, so it is silent too | preview receiver accepts exactly 11 fields; mesh cache carries no report | open (needs session, `📐️tessellate`, flow host receiver, UI) |
| 1.3 | Curve overlap intervals and unresolved contacts have no flow consumer | no use of `CurveContactNotice` in `F/`; `B/💡️queries/✂️intersect/➰️curve-curve/🦀️.rs` | output port plus notice | open |

## 2. Refusals of sensible input

| # | Gap | Evidence | State |
|---|---|---|---|
| 2.1 | Oversized blend on a circular edge (cylinder rim) refused; straight edges are already clamped | `B/🛠️operations/🎨️blend/🔪️face-surgery/🦀️.rs` | patch 201 (E) clamps to radius − radius/1000; holes reached by a radius still refused (`blend.hole-in-blend-region`) |
| 2.2 | Coincident or tangent face pairs fail a boolean (whole spheres excepted) | `B/💡️queries/✂️intersect/🏄️surfaces/🏄️surface-surface/✈️plane-pairs/🦀️.rs:387`, `B/🛠️operations/🔀️boolean/🧵️stitch/🖇️imprint-face-pairs/🦀️.rs:19` | open |
| 2.3 | Direct polyline refuses doubled points; the retained path merges them (direct ≠ retained) | `B/🛠️operations/🧱️primitives/🦀️.rs:713,883` | open |
| 2.4 | Retained interpolate/approximate refuses a degree or control count the direct path reduces (direct ≠ retained) | `F/〰️analytic-curves/🪜️stages/🔎️inputs/🦀️.rs:114` | open |
| 2.5 | Face from 5 or more slightly warped points refused | `B/🛠️operations/🧱️primitives/🦀️.rs:821,954` | open |
| 2.6 | STEP: retained import refuses unreadable or mixed units, assemblies with placements, more than 64 solids; direct adjusts | `STEP/📥️retained-read/🦀️.rs` | open (B `301-3d-import` changes this path: recheck after landing) |
| 2.7 | Mesh import: non-manifold winding refused after tolerance welding | `B/⚙️engine/📦️mesh-io/🦀️.rs:181,413` | open |
| 2.8 | Offset: corner splits, edge collapse, collapsing radius, self-intersecting torus | `B/🛠️operations/↔️offset/⏱️jobs/🦀️.rs:113,138,1038` | open (convex planar solids are adjusted) |
| 2.9 | Non-uniform scale of a conic without recipe refused | `B/🛠️operations/✏️editors/🔁️transform/🦀️.rs:67` | open |
| 2.10 | OBJ/mesh polygons that are warped, self-intersecting or with stray holes refused | `🧰️framework/🔨️modules/🏗️mesh-engine/🔺️face-triangulation/🦀️.rs:46,72` | open (`21-obj-polygon-refusals` never wired) |
| 2.11 | Retained loft needs exactly 2 profiles (falls back to the direct loft, so accepted but not steppable); closed loft has no flow input | `F/〰️analytic-curves/🦀️.rs:455` | open |

## 3. Missing progress and cancellation

| # | Gap | Evidence (live) | State |
|---|---|---|---|
| 3.1 | Transforms, patterns, sweeps, measures, queries, import/export, fits run in one call | `F/🛠️operators/` direct `evaluate` calls; `run_single` | B `186`–`197` steps them; recheck the list after landing |
| 3.2 | Revolve and helical sweep have no stepped route from flow; sweep only the straight planar case | `F/〰️analytic-curves/🦀️.rs:463-495` | check against B `186` |
| 3.3 | Booleans from the retained path | — | B `185`, `189` |

## 4. Speed

Not measured. `GRANTS.md` (retained memory quotes) and benchmarks of booleans, fillets, tessellation and distance follow the first native run. Known from reading: fitted tessellation of long curved faces (port of the algorithm, `generation3d-refusals.md` row 3).

## 5. Missing operators (against OpenCascade / Grasshopper)

| # | Missing | Note |
|---|---|---|
| 5.1 | Trim, extend, untrim surface | curve trim/extend only |
| 5.2 | Surface curvature operator | kernel has `principal_curvatures`, flow does not expose it |
| 5.3 | Principal axes of inertia in `massProperties` | `B/💡️queries/🔎️analysis/🛞️mass/🦀️.rs` computes them, the flow output has the tensor only |
| 5.4 | Closed loft, guide rails, twist | loft takes profiles only |
| 5.5 | Silhouette, projection onto surfaces | curve projection only |
| 5.6 | Remesh; non-manifold and degenerate mesh repair | weld, fill holes, orient, decimate, subdivide exist |
| 5.7 | Surface fit to points | grid surfaces only |
| 5.8 | 3MF, IGES | STEP, STL, OBJ, DWG exist |
| 5.9 | Sheet union | `boolean.sheet-operand` refusal |

## Not yet checked

Chamfer refusals per variant, curve offset refusals, subdivision scheme, sheet operands reachable from flow, result equality of direct and stepped routes (needs the native run).
