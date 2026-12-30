# 🔍️ Fix: B-Rep intersection, evaluation and deconstruct

Nothing Rust was compiled or run. `B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`.

## Apply next (blocking)

`generation3d-fix-intersect-neighbours.patch` in this folder (`patch -p1` from the repo root; dry run was clean). 13 files outside my ownership that encode the old behaviour:

- `E/🧾️register-operators/🧊️schemas-primitives-and-curves/🦀️.rs`: drop `ChannelSpec::list_output("errors", vec![])`. Until applied, `brep.brep` declares an output it no longer emits.
- `E/🧪️tests/🔬️unit/`: `deconstruct.json`, `line-intersections.json`, six contact fixtures (`output: points`), `original-line-conic.rs`, `original-queries.rs`, `original-sections.rs`.
- generation3d `〰️brep-curve/🔣️.json`: line tangent `[3,4,0]` → `[0.6,0.8,0]`.

## Findings

| Finding | Verdict | Evidence and fix |
|---|---|---|
| #2 hits joined into a wire | Confirmed | Job path built a vertex or `PolygonWireRecipe::Contacts` wire; sync path used `wire_from_points`. Both now emit `points`: a list of point dictionaries with `parameterA`, `parameterB`, `tangent` (curve-curve) or `parameter`, `u`, `v` (curve-surface). No hit is an empty list. `multiplicity` is not published (always 1 on analytic paths). |
| Section/surfaceSurface error on empty | Confirmed | Both return an empty list. Section decides miss/touch exactly for spheres, cylinders, cones, frusta, tori and all-planar solids (`original_section_is_empty`); other solids still go to the planner. |
| #11 finiteness/domain | Partly rejected | The operator (job) path already checked finiteness; only the `*_sync` path did not. Domain checks were missing on both (NURBS extrapolated, cone `v<0` accepted): added. |
| #11 tangent unnormalised | Confirmed | Unit tangent on both paths; zero derivative is refused. |
| #14 `errors` always empty | Confirmed | Channel removed (job side done, spec line in the patch). A missing label still fails the node, as before. |
| Sampling misses hits (N=24) | Confirmed in part | Bézier clipping ran first; N=24 ran only when it found nothing, and Newton gave up on a singular Jacobian (tangency). Replaced by flatness-bounded branch-and-bound, damped Gauss-Newton and contact clustering; coincident stretches and work overrun are refused. |
| Marching returns empty silently | Confirmed | `general_marching` returns `Err(Unresolved)` when contact evidence exists and no branch survives. A partly lost result (some branches traced, others not) is still silent. |
| #13 geometric selection queries | Confirmed, **not done** | Needs `NODE_KERNEL_METHOD`, kernel contract and catalogue rows outside my ownership plus a new funded job that cannot be compiled here. Suggested shape: `brep.select.edges`/`faces` by plane, radius or adjacency, emitting the label JSON text `brep.brep` already takes. |

## Refusal texts

`EvaluationRefusal` (`B/💡️queries/✂️intersect`) carries English and German. `ValueError`/`BrepError` carry only English, so the German text is not surfaced on the operator path. The other intersection refusals were English-only before and still are.

## Files changed

- `B/💡️queries/✂️intersect/`: `🦀️.rs`, `➰️curve-curve/🦀️.rs` and unit tests, `➰️curve-curve/🧪️tests/🔬️unit/{🟦️.ts, 🧫️fixtures/🔣️spline-contacts.json}`, the four surface-surface sources, both `Cargo.toml` (`serde_json` dev-dependency).
- `B/⚙️engine/🔍️intersection-evaluation-and-measure/`: `🦀️.rs`, `✂️line-intersections/🦀️.rs`, `🧪️tests/🔬️unit/{🦀️.rs, 🟦️.ts, 🧫️fixtures/🔣️evaluation-and-sections.json}`.
- `E/〰️analytic-curves/`: `🦀️.rs`, new `🎯️hit-points/🦀️.rs`, `🧊️deconstruct/🦀️.rs`, `🧾️topology-output/🦀️.rs`.
- `E/🧲️features-intersect-evaluate-and-topology/🦀️.rs`, `E/🧾️register-operators/🔍️intersection-and-evaluation-operators/🦀️.rs`.
- `E/🧩️component/🔣️.json`: the two operators' output entries (four embedded copies each).

## For owners of other areas

- `E/🧩️component/🛂️.descriptor.semio` is generated and stale: regenerate. The `errors` entry in `🔣️.json` goes away with it.
- generation3d `brep-intersect` widgets still join hits into a wire (`points_output`). Diff in its `🦀️.rs`, plus remove the `wire` output of `curveCurve`/`curveSurface` from `🔣️brep-intersect.json` and its fixtures:

```diff
-    let mut result = outputs([("points", GeometryValue::List(points.iter().copied().map(GeometryValue::Point).collect()))]);
-    if points.len() >= 2 {
-        let wire = work.session.brep().polyline_wire_sync(&points).map_err(|error| kernel_fault(&error))?;
-        result.cold_insert("wire".to_string(), work.export(&wire)?);
-    }
-    Ok(result)
+    Ok(outputs([("points", GeometryValue::List(points.iter().copied().map(GeometryValue::Point).collect()))]))
```
(`work` then becomes unused in `points_output`; drop the parameter.)
- Now dead: `original_curve_curve_contacts` / `original_curve_plane_contacts` (spatial-kernel `🧠️session-core` and the engine delegates in `✂️line-intersections`), `wire_from_points`, `PolygonWireRecipe::Contacts`.
- No example document under `✏️s` wires the changed outputs (grep of the operator ids found only catalogue, inference, terminology and test files).

## Tests

TypeScript oracles: see "Test runs" below. No Rust test has run.

## Cargo verdicts needed

`semio-framework-3d-brep-intersect`, `semio-framework-3d-brep-intersect-tests`, `semio-framework-3d-brep-engine` (new `evaluation`/`section`/contact tests), `semio-framework-3d-brep-engine-unit-tests`, `semio-framework-3d-brep-offset` and `semio-framework-3d-brep-boolean` (marching can now refuse), `semio-s-plugin-flow-brep-original-jobs`, `semio-s-plugin-flow-brep`, `semio-s-plugin-flow-brep-tests` (after the patch), `semio-s-spatial-kernel-semio-session`, `semio-s-artifact-procedural-3d-brep-intersect`.

Tests: `spline_contacts_match_the_analytic_fixture`, the existing curve-curve and surface-surface laws, `curve_tangents_are_unit_length_and_parameters_are_admitted`, `a_plane_that_misses_or_touches_a_solid_has_an_empty_section`, `contacts_carry_their_parameters_and_disjoint_supports_are_empty`, and the extension suites named in the patch.

Risks to check first: allocation accounting and grant sizes of the new `Hits`/`Empty` job outputs; leaf counts of the new curve-curve isolation at very small tolerances.

## Test runs

- Run `20261222T142113741Z-62235-tp3932`: passed. `➰️curve-curve/🧪️tests/🔬️unit/🟦️.ts` 2/2, `🔍️intersection-evaluation-and-measure/🧪️tests/🔬️unit/🟦️.ts` 3/3.
- Run `20261222T134109155Z-8811-uotw31`: exit 1 before any test ran (repo tooling: the pinned partition held no `⚙️runtime` kernel); the retry above succeeded.
