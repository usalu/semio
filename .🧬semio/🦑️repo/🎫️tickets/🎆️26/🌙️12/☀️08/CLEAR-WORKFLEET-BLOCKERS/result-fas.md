# Lane FAS result (12/11 ~18:30)

## Done
- `semio-s-fem-app-surface`: added the missing `semio-framework` path dependency (`✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/📦️packages/🦀️rust/Cargo.toml`, same relative-path style as its sibling framework deps).
- `ArtifactExecutableIdentity::named(&str)` added in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪪️identity/🦀️.rs` (64-bit FNV-1a of the explicit schema id, stable across processes); unit test in `🪪️identity/🧪️tests/executable-identity.rs` (written, NOT run).
- Mismatches found once the FEM 2D editor compiled against BOS's API:
  - `ToolJobFactory::execution_contract_of(&self, key)` (used by FEM 2D/3D factories) did not exist: added to the trait in `🔨️modules/🎯️action-bus/🦀️.rs` with a default answering `execution_contract()`; `register`/`register_once` now validate and store the contract per key; owner registration (`📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs`) uses the per-key contract.
  - `semio_plugin::ArtifactBoundedOneShotInputs` was not reachable at the crate root: explicit `pub use tool_contract::ArtifactBoundedOneShotInputs;` in `🔌️plugin/🦀️.rs`.
  - FEM 2D `CanvasPointerUp` lacked the `path` field its wire parser sets: added `path: Vec<[f64;2]>` (`#[value(default)]`) and routed a non-empty, non-cancelled path to the existing `canvas_gesture::pointer_release`.

## Verified by
`repo cargo ... check --manifest-path ✏️s/.../🧊️3d/Cargo.toml -p semio-s-artifact-fem-3d-editor` (lib): Finished, exit 0 (builds the 2D editor as a dependency too).

## Not done
No tests run (identity test, FEM tests); `--tests` builds depend on MUC's testing-laws work. 2D editor was not checked in its own workspace separately.
