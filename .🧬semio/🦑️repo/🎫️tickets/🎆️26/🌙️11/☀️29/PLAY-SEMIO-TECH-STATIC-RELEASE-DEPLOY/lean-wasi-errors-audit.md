# Lean WASI Compiler Errors

Read-only scan of `wL5BzpZ/l/cargo-release-00-lean.log` found four compiler diagnostics and three package failure summaries. No other `error[...]` or `error:` lines were present at the time of inspection.

1. `semio-hub-stdio-catalog`: E0433 at `🌎️hub/🧩️compositions/🗄️stdio/🤖️generated/🧩️composition/🦀️.rs:5` for `semio_s_artifact_stdio_ifc_catalog` and `semio_s_artifact_stdio_semio_catalog`. The catalog manifest under `🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml` lists these only in `cfg(not(target_arch = "wasm32"))`, while generated runtime contributions invoke them unconditionally. The captured manifest and generated source match live at inspection. No live repair evidenced.
2. `semio-s-artifact-energy-model-editor`: E0308 at `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️editor-impl/🦀️.rs:33`: `energy_child_restore_projection` expects `snapshot::reference::EnergyModelSnapshot` but receives `snapshot::EnergyModelSnapshot`.
3. `semio-s-artifact-energy-model-viewer`: E0308 at the sibling `👁️viewer/🦀️.rs:174`, same type mismatch and projection call. Both captured caller files match live at inspection; no live repair evidenced. The projection definition and its shared snapshot authority need tracing before choosing a repair.

Separate noncompiler warnings name FEM 3D editor, Flow editor and Flow viewer units over the 1536 MB library budget; they are not counted as Rust errors, but the native driver may enforce its ceiling at completion. No compilation or source mutation was performed for this audit.
