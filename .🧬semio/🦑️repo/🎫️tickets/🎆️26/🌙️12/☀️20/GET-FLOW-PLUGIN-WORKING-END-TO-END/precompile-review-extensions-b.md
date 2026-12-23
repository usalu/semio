# 🔬️ Precompile review: dictionary, draw, bim, brep

Read by eye against the current core. Nothing was compiled or run. Paths are relative to `✏️s/🔌️plugins/🌊️flow/🧩️extensions`.

## ✅️ Fixed (definite compile errors)

| File | Error | Fix |
|---|---|---|
| `🖍️draw/🧪️tests/🔬️unit/🦀️.rs` | `evaluate` returned `ColdOwner<Dictionary>` as `Dictionary` | `.map(ColdOwner::into_inner)` |
| `🖍️draw` domain modules, unit and guest tests | `crate::geometry`, `crate::values`, `crate::KERNEL_TEST_LOCK`: the package glue mounts the extension as a private `component` module, so private items are not at the crate root | `super::` paths (the unit test reaches the lock through `use super::*`) |
| `🏗️bim` domain modules | same, for `crate::model`, `operator`, `elements`, `data` | `super::` paths |
| `📐️brep/🧲️selection`, `🗺️planes` | `SurfaceKind` / `CurveKind` compared with `&str` | enum variants; dependency `semio-framework-3d-brep-analysis` |
| `📐️brep/〽️paths` | `brep_representation::tolerance` does not exist | `semio_framework_3d_brep_tolerance::Tol`; dependency added |
| `📐️brep/🥽️mesh/📇️registration` | `describe` not imported | added to `use super::{…}` |
| `📐️brep/🧪️tests/🔬️unit/🧭️modelling.rs` | `dispatch_cold` result wrapped in `ColdOwner` twice (2 places) | wrapper removed |
| same | `cancelling` never declared; `caller.retire` (takes `self`) called twice | first run uses `cancelling`, second declares `caller`; one retire each |

`brep/Cargo.lock` needs the two new path dependencies on the next build.

## 🧱️ Core problems

None found in these four. Already listed by the extension authors: engine-derived short names of `bim.<schema>` components collide; `text_schema` in the spatial-kernel session has no caller left.

## ❓️ Uncertain

- Closure parameter inference and `Send` bounds in `brep/⏳️staged`, `〽️paths`, `🍰️slicing` can only be settled by the compiler.
- `flow_extension_sdk` and `semio_framework` imports in the `extension_guest` modules of draw and bim may warn as unused.
- Harness (`ext-harness/Cargo.toml`): no missing dependency seen for dictionary, draw or bim.

## ✔️ Static checks that passed

- Registered ids, translations and fixture operators agree: dictionary 38, draw 62, bim 55, brep modelling 28 (also catalogue and `COMPOSED_OPERATOR_QUALITY`).
- Draw kernel calls match the current signatures (`drawing-kernel-fixes.md`). bim does not call the drawing kernel.

## 📭️ Not read

- `🖍️draw/📡️text` (only its imports).
- brep: the pre-existing operator modules, `〰️analytic-curves`, `📐️tessellate`, `💡️inferences`, the `original-*` tests, `🧪️tests/🔬️unit/🦀️.rs` and its package glue. Of `🧾️register-operators` only the modelling operators and the root were read; the others got an argument-count check of the registration helpers.

## ➕️ Second pass: the rest of brep, and draw's text module

No further definite error found; no file changed. `brep/Cargo.lock` was not touched.

- Read as diffs against `HEAD` (their unchanged parts were not reread): brep `🦀️.rs`, `💡️inferences/📐️geometry`, `📐️tessellate`, unit tests `🦀️.rs` and package glue, the extension-guest test, draw `📡️text/🧑️owner`.
- Read whole: the non-modelling files of `🧾️register-operators`, `🧪️tests/🎟️claims`.
- Checked new calls against their definitions (claim ledger and tickets, drawing claims, session geometry handles, manifest shape) and searched brep for names that were removed (`build_manifest_json`, the old topic function, `q(`, `brep.text`): none left.
- Not reread, identical to `HEAD` apart from index noise: the other brep operator modules, `〰️analytic-curves`, `💡️inferences/🧮️evaluation`, `🥽️mesh/🧮️operator-core`, the `original-*` tests, and draw's other `📡️text` files (only their imports were listed). A core change that breaks them would only show in the build.
