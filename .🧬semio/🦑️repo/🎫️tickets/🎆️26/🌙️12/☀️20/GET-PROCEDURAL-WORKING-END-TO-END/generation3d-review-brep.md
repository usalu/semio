# 🔎️ Compile review: B-Rep operations, queries, representation

`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`. Read-only review by eye. No cargo, build or test was run, so this is not a compile verdict.

## Scope checked

Every changed and new non-TypeScript hunk under `B/🛠️operations`, `B/💡️queries` and `B/📸️representation`: module mounts, visibility through `use super::*`, changed signatures and their callers (`variable_fillet`, `fillet_variable`, `attach_with_pcurves`, `transform_wire`, `sample_edge_polyline`, `general_marching`, `plane_torus`, `face_surface` users), match exhaustiveness over `Curve3` and `Surface`, dev-dependencies of the new tests, `include_str!` targets.

## Defects found and fixed

No compile defect found. One formatting fix: `B/🛠️operations/↔️offset/⏱️jobs/🦀️.rs` `OffsetFaceJob::new`, over-indented `let plan`.

## Outside this review's compile path (pre-existing, not fixed)

- `B/💡️queries/🧪️tests/🥣️companion/🦀️.rs`: imports private modules of the queries crate (`use face_samples_and_closest_point::full_sphere;` and siblings), which an external crate cannot name. Its package is not listed in the root `Cargo.toml`. The changed line only follows the rename.
- `B/⚙️engine/🧠️native-registry/📦️packages/🦀️rust/Cargo.toml`: the source imports `semio_framework_3d_brep_offset` and `semio_framework_3d_brep_sweep` (already at `HEAD`), but the manifest declares neither. The package is not listed in the root `Cargo.toml`, so a normal workspace check does not build it. If it is meant to build, it needs:

```diff
 [dependencies]
+semio-framework-3d-brep-offset.workspace = true
+semio-framework-3d-brep-sweep.workspace = true
```

It may miss more than these two; only these were checked. This is in `⚙️engine`, which this review does not edit.

## Not settled

- Type inference, borrow checking and lint results need the compiler; the least certain spots are the closure in `cluster_contacts` (`➰️curve-curve`), `SmoothSolid::recognize` (`↔️offset/⏱️jobs`) and `rationalize_conics` (`➡️sweep/🧮️sweep-machinery`).
- `B/⚙️engine/**` and `✏️s/**` were not reviewed beyond confirming that callers of the changed signatures pass the new arguments.
- Behaviour note, not a compile issue: `segments_for_chord_deviation` no longer caps its count at 200 000; `edge-sampling` and the job's analytic curve count refuse above the limit, but `🧵️wire-preview` uses the count without its own limit check; verify at run time with extreme deflections.
- No test verdict exists for any of the new Rust or TypeScript tests.

## Test-crate compile fixes (job log `165127-37999`)

Nothing compiled or run.

- `💡️queries/✂️intersect/🧪️tests/🥣️companion/🦀️.rs`: removed the imports of private inner modules (the public-API tests never used them) and the `intersection-numerics` mount. Those four laws need `pub(super)` functions and already run in the library's own `#[cfg(test)] mod tests`; the ambiguous `abs` was a cascade.
- `💡️queries/🧪️tests/🥣️companion/🦀️.rs`: same pattern. Removed private-module imports and the classification mount (private items; the library runs it).
- `🛠️operations/🎨️blend/⏱️blend-job/🦀️.rs`: `hole_feature_edges` now borrows `selected_set` before it is moved (E0382 in `brep-offset`).
- No testkit feature, public path or `Cargo.toml` change.
- Open: `brep-curve-tests` and `mesh-clipping-tests` failed only on a missing path in this log, so their later errors are not visible yet.
