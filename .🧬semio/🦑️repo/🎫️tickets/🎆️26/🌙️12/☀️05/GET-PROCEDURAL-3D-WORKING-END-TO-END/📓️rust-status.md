# Rust status (in progress)

## Infrastructure notes
- `repo run @semio-tech/procedural-generation3d-rs:check` queued ~40 min at the capacity gate (other agents' builds); killed and replaced by `repo cargo --store=shared --configuration=prototype --parallelism=2 -- ...` which went through the same gate but admitted.
- Each cargo job takes 1h+ cold. Generation3d workspace and composition workspace are separate cargo workspaces, so they cannot share one invocation.

## Run 1: `check -p semio-s-artifact-procedural-generation3d --tests` (cargo-check.log)
- exit 101: E0432 in framework `semio-plugin-instance-app` (`drive_framework_reserved_registry_job_renewing` not found). Snapshot was stale; the live tree already uses `drive_framework_reserved_registry_job` (fixed by another agent). Needs rerun on live tree.

## Run 2: composition `test -p semio-s-composition-laws` generation3d targets (comp-test.log)
- exit 101: 14 compile errors in target `generation3d-app-laws-editor-commands` (test code rotted against APIs). Fixed in `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/`:
  - `✅️flow-eval-resolve/🧪️tests/🔬️unit/🦀️.rs`, `…/🔬️budget/🦀️.rs`: `SharedOwner<NeuralCache>.get()` shadows `NeuralCache::get(hash)`; now `cache.get().get(hash)`.
  - `…/🔬️budget/🦀️.rs`, `🔓️flow-eval-release/🧪️tests/🔬️unit/🦀️.rs`: `FlowEvalRelease` gained `brep_evaluation_parked/brep_tessellation_parked/math_parked`; `release_invocations_for` now takes `(payload, Option<&str>, Option<&str>)`. Tests set both brep flags true and match the fixture `release.capabilities`.
  - `🧩️add-widget/🧪️tests/🔬️unit/🦀️.rs`, `➖️remove-widget/🧪️tests/🔬️unit/🦀️.rs`: `AddWidget` gained source_widget/source_port/target_port/source_revision; payload reads them from the fixture; `.into()` for `OriginalTurnFailure` match arm; `dag.graph.host_snapshot`.
- Rerun in progress: comp-test2.log.
