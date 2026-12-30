# 🔎️ Compile review: engine, flow brep, generation3d, callers (2026-12-22)

Read-only reasoning against definitions. No cargo, build or test ran.
`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`, `G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d`.

## Open compile blockers (not edited: merge agent owns these files)

The files under `E` were replaced by another machine's versions at 16:00. At 16:05 they did not yet carry our changes:

| File:line | Defect |
|---|---|
| `E/🧾️register-operators/🧮️booleans-transforms-and-solid-features/🦀️.rs:125` | `Box::new(FilletVariable(..))`: the type is gone from `🧲️features…/🦀️.rs` (**error**). Needs `FilletVariableSelected` (`fillet_variable_sync` with `read_geometry_list(i, "edges")`) and the `edges` list channel. |
| `E/🦀️.rs:280` | imports `FilletVariable` (**error**). |
| `E/🦀️.rs` `NODE_KERNEL_METHOD`, `use measure_utilities_and_io::{..}`; `📐️measurement-…/🦀️.rs` | `brep.measure.massProperties` not mapped, imported or registered; `MassProperties` in `📏️measure-utilities-and-io` is never constructed (warning, catalogue coverage test expects 94). |
| `E/🧾️register-operators/🔍️intersection-and-evaluation-operators/🦀️.rs` | `curveCurve` / `curveSurface` must declare `points` (`topology_output("P","Pts","points","point")`, produces `["point","list"]`); the operators emit `points`, not `wire`. |
| `E/🧾️register-operators/🧊️schemas-primitives-and-curves/🦀️.rs:40` | `ChannelSpec::list_output("errors", vec![])` is still declared but no longer emitted. |
| `E/🥽️mesh/📇️registration/🦀️.rs` | check the `decimate` summary ("refuses a target ratio it cannot reach"). |

## Fixed

| File | Defect |
|---|---|
| `E/🧪️tests/🔬️unit/🎯️original-line-conic.rs:5,8` | unused imports `GeometryKind`, `read_geometry` after the contact test rewrite. |
| `E/🧪️tests/🔬️unit/🧭️original-queries.rs` (`original_conic_plane_contacts_…`) | unused import `read_geometry`. |

No other compile defect found.

## Checked

- `B/⚙️engine`: every changed hunk and the four new Rust test modules (imports, `#[path]`, fixtures, private-item visibility), `BrepOperation::FilletVariable` and `BrepKernel` callers repo-wide, `export_solid_*` callers, removed `PolygonWireRecipe::Contacts` / contact helpers.
- `E`: analytic curves, hit points, deconstruct, topology output, features, booleans, primitives, measure, evaluation inference (main signatures), changed tests.
- `G`: every changed `.rs` hunk, new mesh-workbench test, crate dependencies for new uses.
- STEP geometry (mounted by both `stdio-step` and `step-geometry`), CAD io, process3d converters.
- 36 changed or new JSON files in scope parse.

## Not settled

- `E/💡️inferences/🧮️evaluation/🦀️.rs` (new, modified today 05:38, not from a `generation3d-fix-*` report): `semio_framework_pack_json` `json!`/`parse` usage, `semio_plugin` inference service types and the flow snapshot decode path were only partly checked. It needs the 14 new dependencies already in `E/📦️packages/🦀️rust/Cargo.toml`; `E/Cargo.lock` and dependents' lockfiles must match.
- CAD and STEP `snapshot_inference` / `infer_composed` changes (framework-wide refactor) were not verified.
- `B/{🛠️operations,💡️queries,📸️representation}`, mesh-engine, geometry and 3d mesh belong to other reviewers; only signatures used by callers were read.
- Clippy lints were not evaluated beyond unused imports.
- `git status` once failed with `unable to read tree` (concurrent change to `.git`); diffs were taken against `f7277870b18d`.
