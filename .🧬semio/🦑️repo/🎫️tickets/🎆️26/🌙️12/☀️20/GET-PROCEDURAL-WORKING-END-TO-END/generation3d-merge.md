# 🔀️ Merge of replaced files, 2026-12-22

`E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`. Base = `git show HEAD:<path>` taken before commit `…782` (16:01). Nothing was built or run.

## Merged (incoming refactor kept, our hunks re-applied)

| File | Re-applied |
|---|---|
| `E/🦀️.rs` | `brep.measure.massProperties` in `NODE_KERNEL_METHOD`; `MassProperties` import; `FilletVariable` import dropped. The evaluation inference hunks were already incoming |
| `E/🧾️register-operators/📐️measurement-utility-and-topology-operators/🦀️.rs` | `massProperties` registration, rewritten to the incoming `operator_info(id, inputs, outputs, group)` form |
| `E/🧾️register-operators/🔍️intersection-and-evaluation-operators/🦀️.rs` | curveCurve and curveSurface emit `points`, produce `point`/`list` |
| `E/🧾️register-operators/🧊️schemas-primitives-and-curves/🦀️.rs` | no `errors` output on `brep.brep` |
| `E/🧾️register-operators/🧮️booleans-transforms-and-solid-features/🦀️.rs` | `FilletVariableSelected` with `edges` |
| `E/🧪️tests/🔬️unit/🦀️.rs` | port-contract registry test re-appended; incoming quality test kept |
| `E/🥽️mesh/📇️registration/🦀️.rs` | not edited, see conflict 1 |

No entry under `🧊️3d`, `🏗️mesh-engine`, `📐️geometry` or generation3d.

## Conflicts and open points

1. Incoming code moved operator names and summaries into a catalogue (`E/🥽️mesh/🏷️catalogue/🦀️.rs`, `describe`), which has **not arrived**. When it does it needs:
   - `brep.measure.massProperties`: "Mass Properties" / "Mass" / `emoji:⚖️`, "Volume, area, centroid and centroid inertia of a solid or compound"
   - `brep.mesh.decimate`: "Approximate mesh simplification by shortest-edge collapse with winding and manifold checks; refuses a target ratio it cannot reach."
   - `brep.solid.filletVariable`: "Variable fillet of the given edges"
   - `brep.intersect.curveCurve` / `curveSurface`: must describe a `points` output
2. Would not compile yet. Missing modules: `E/⏳️staged`, `🗺️planes`, `〽️paths`, `🧲️selection`, `🍰️slicing`, `E/🧾️register-operators/🧭️modelling-operators`, `E/🥽️mesh/🏷️catalogue`.
3. When the modelling operators arrive, each input needs `value_types`, and whole-list inputs need `list` or a collection plus a row in `E/🧪️tests/🧫️fixtures/🧺️whole-ports/🔣️.json`.
4. `E/🧩️component/🔣️.json` was not checked against the incoming declarations.

## Second round (brep, after the 19:49 incoming version)

Incoming kept as base. Re-applied: `massProperties` kernel-method row and `MassProperties` import, `FilletVariable` import dropped, no `errors` output on `brep.brep`, registry-walking port test. Added what the new catalogue design needs: translations (en, de) and catalogue entries for `massProperties`, translated `edges` of `filletVariable` and `points` of the curve intersections (stale `wire` removed), modelling cases for `massProperties` and `filletVariable`, and `curve.join.curves`, `bool.unionAll.solids`, `intersect.contours.heights` in the whole-ports fixture. The translation and catalogue points of round one are closed; all previously missing modules have arrived.

Open: `🧩️component/🔣️.json` must be regenerated (the manifest test and `🧺️whole-ports.test.ts` read it). Nothing was built or run. Patch of the extension against `HEAD`: `generation3d-flow-brep.patch`.

## Third round (`🧊️3d`, 21:03 incoming versions)

`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`. Incoming kept as base; `replaced.log` lists only these two under `🧊️3d`. Nothing was built or run.

- `B/⚙️engine/🦀️.rs`: re-added the `SolidMassProperties` re-export and the `solid_mass_properties` import (used by the kernel trait impl and `mass_properties_sync` through `use super::*`). Incoming `wire_topology` module kept.
- `B/⚙️engine/🧪️tests/🧫️fixtures/⏱️operation-jobs/🔣️.json`: re-applied `filletVariable` `edges`, `sweep-square-bent-path` values, `section`/`split` unit counts. Incoming exact values of `revolve-offset-face-half-turn` kept.

Open: `B/⚙️engine/🧵️wire-topology/🦀️.rs` is declared by the incoming engine but has not arrived; the crate and its callers (engine unit tests, CAD interaction) do not compile until it does.

## Fourth round (`🧊️3d`, 21:09–21:11 incoming versions)

`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`. Incoming kept as base; handles every later `🧊️3d` entry of `replaced.log` (95 lines). Nothing was built or run; callers were checked by search.

| File | Re-applied |
|---|---|
| `B/⚙️engine/🧱️primitive-and-curve-constructors/🦀️.rs` | `refused`, `require_sizes`, size/point/degree/control/duplicate refusals, `approximate_curve_fit_sync` without clamp, B-spline helix (`helix_nurbs`), `mod tests` mount |
| same, incoming `control_point_curve_sync`, `smooth_curve_sync` | new `PointNotFinite` refusal; repeated points now `PointsCoincide` |
| `B/📸️representation/➰️curve/🦀️.rs` | `pub mod helix`, coarse-span fallback in `transformed_via_nurbs` |
| `B/🛠️operations/➡️sweep/🦀️.rs`, `🧮️sweep-machinery/🦀️.rs` | three-way merge without conflicts: in-place profile, `rationalize_conics`, refusals, station cap |
| `B/🛠️operations/➡️sweep/🧪️tests/🔬️unit/🦀️.rs` | placement, helical-tube and refusal tests appended, on `solid_signed_volume`; incoming `helical_sweep_volume_is_area_times_helix_length` kept |
| `B/🛠️operations/🔁️transform/🦀️.rs` | refusals, `transform_wire` returns `Result`; one import conflict resolved. Only caller (engine `🔀️boolean-transform-and-copy`) already handles it |

`HelixWireRecipe` still exists for the retained route (diff D1 of the primitives report stays open); the cold route no longer uses it. `helix_nurbs` exists. The generation3d helix fixture already expects a curve.

## Fifth round (`🧩tessellation`, 21:35–21:37 incoming versions)

Incoming `🦀️.rs` and `🧊️face-meshing` kept as base; their sibling files had not arrived, so ours were adapted to them: tolerance 1.4, 8 passes, `refine_adaptive -> bool`, `unconverged_faces`, `triangle_deviation`. Dropped: `DeflectionUnreachable`, `UndefinedNormal`, centroid probe. Re-applied: `InvalidDeflection`, `DegenerateHole`, `SegmentLimit`, `sample_edge_polyline -> Result`, watertight mount (now asserts chordal bounds only for converged reports). Nothing was built or run.

Open: the incoming `🧫️fixtures/🪴️refinement` expects no inserted points on flat faces; its test and refinement code have not arrived. Nothing outside the folder reads `unconverged_faces`: surface it from `⚙️engine/🪅️shape-value` (`into_mesh`).

## Sixth round (`🧩tessellation`, 21:54 incoming siblings)

Incoming `🔺️triangulation-and-refinement` and `🧪️tests/🔒️internal` taken as base; `refine_adaptive` and `triangle_deviation` signatures already matched the fifth round, which this supersedes for both files and for the open fixture point. Only change: removed the incoming `SplitJob` probe again (`SplitJob` has no `tessellate` phase here and the ownership fixture has no `callerProbeTurns`). Nothing was built or run.

## Seventh round (`📐️step` geometry, `🦀️.rs` replaced)

Incoming kept as base (wire export through `write_wireframe` / `wire_edge_ids`). Re-applied: `📏️import-contract` mount and re-exports, `import_step` / `import_step_in` unit scaling, `import_step_solid` with the multiple-solids refusal, `import_step_document` for the unit-preserving `StepSolidImporter`. CAD `🚪️io/🦀️.rs` `import_step_object` calls `import_step_solid` again (its incoming version had dropped it). Unit test file with our unit/multi-solid tests accepted. Nothing was built or run.

Open: the readers still build solids only, so a wireframe representation written by the export is not imported back.

- generation3d `🦀️.rs` replaced again: kept theirs (keybinding `shift+m`), re-applied the example roster from `examples()` and the two show-mode descriptions.
