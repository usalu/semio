# 3D outgoing findings (publication-1222.md §7.4)

Result: nothing restored. Every absent line is replaced by a change that is present in the current code. Checked by reading only; nothing was compiled or tested.

`G` = generation3d `🏅️standards/🔖️1/🪆️subsets/✳️any`, `B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `M` = `🧰️framework/🔨️modules/🧊️3d/🥽️mesh`.

- `G/📚️examples/🥽️mesh-workbench/🖼️assets/🥽️mesh-workbench/🗣️.dsl.semio`: deliberate; the layout key `preview` is now `toBrep`, matching the neuron and synapse in the same file.
- `G/🧬️schema/💡️inferences/📐️geometry/✂️brep-intersect/🦀️.rs`: deliberate; the `wire` output is gone and the catalogue declares only `points` for curveCurve and curveSurface.
- `M/📝️journal/🏗️gestures/🦀️.rs`: deliberate; same import plus `MeshRefusal`.
- `B/⚙️engine/⏱️operation-jobs/🦀️.rs`: deliberate; the "returned" line is only the `#[cfg(test)]` of the new `blend_law_tests` mount. The removed unit mount stays removed (mounted by `⚙️engine/🧪️tests/🥣️companion`).
- `M/📄️document/🔺️polygon-triangulation/🦀️.rs`: deliberate; the keyhole bridge and fan fallbacks are replaced by `triangulate_face` and typed refusals (concave and holed faces). All callers handle the `Result`.
- `B/⚙️engine/📦️mesh-io/🧪️tests/🔬️unit/🔣️import-rollback.json`: deliberate; the message now carries the bilingual text of `NON_MANIFOLD` in mesh-io.
- `B/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs`: deliberate; `intersect_sync` goes through `boolean_sync`, and compounds are now transformed, so the doc and error text name them.
- `G/🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/〰️brep-curve/🔣️.json`: deliberate; the line tangent is unit length (`unit_tangent`), clamped spline requests are refused (`curve.spline-controls`), and a zero helix axis is refused (`curve.helix-axis`).
- `B/⚙️engine/🔍️intersection-evaluation-and-measure/✂️line-intersections/🦀️.rs`: deliberate; `*_contacts` became `*_hits` with parameters. No caller of the old names remains.
- `B/💡️queries/✂️intersect/🏄️surface-surface/✈️plane-pairs/🦀️.rs`: deliberate; the same lines wrapped in `Result`, because `general_marching` now returns one.
- `B/💡️queries/📏mass-properties/🔁️loop-areas-and-volume-moments/🦀️.rs`: deliberate; the silent `max(1e-5)` tolerance clamp is removed. Quadrature depth stays bounded.
- `B/🛠️operations/➡️sweep/🧪️tests/🔬️unit/🦀️.rs`: no longer flagged; ours contains the current head plus added tests.
- `G/🧬️schema/💡️inferences/📐️geometry/〰️brep-curve/🧪️tests/🔬️unit/🟦️.ts`: deliberate; it follows the fixture (refusal rows, no degree clamp, no zero-axis default).
- `B/🛠️operations/🔀️boolean/🦀️.rs`: deliberate; same import plus `IntersectError`.
- `🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/📝️text/🦀️.rs`: deliberate; OBJ fan triangulation is replaced by `obj_face_triangles`, with the index range check kept before it.
- `B/⚙️engine/🧱️primitive-and-curve-constructors/🦀️.rs`: deliberate; the combined check is split into the typed `PointsCoincide` and a count message, plus a finiteness check.
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🔪️booleans-and-transforms/🦀️.rs`: deliberate; the `as usize` truncation is replaced by `read_pattern_count`, which refuses.
- `B/💡️queries/🧩tessellation/🧪️tests/🔬️unit/🟦️.ts`: deliberate; same three import plus `CylinderGeometry`.
- `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/📤️export/📐️stl.ts`: deliberate; all checks (finite, triangle count, bounds, surface distance, degenerate, closed) are in `📐️fillet-surface.ts`, shared with OBJ.
- `B/💡️queries/✂️intersect/🧪️tests/🥣️companion/🦀️.rs`: deliberate; private imports removed. The dropped `intersection_numerics` mount exists in the library (`🤝️intersection-numerics/🦀️.rs`).
- `B/💡️queries/📏mass-properties/📍️face-edge-and-solid-distance/🦀️.rs`: deliberate; sampled distance is replaced by an exact polyhedron and sphere distance that refuses other pairs. The removed helpers have no other users (`boolean` has its own `gap_1d`).
- `B/💡️queries/🧩tessellation/⏱️tessellation-job/🦀️.rs`: deliberate; the deflection clamp is replaced by `require_deflection` in the job steps, and the segment limit is a typed refusal.
- `B/💡️queries/🧪️tests/🥣️companion/🦀️.rs`: deliberate; private imports removed. The dropped `classification` mount exists in the library (`🏷️classification/🦀️.rs`); the mass-properties and bounding-volume mounts remain.
- `B/🛠️operations/🎨️blend/🦀️.rs`: deliberate; same import plus `require_amounts`.
