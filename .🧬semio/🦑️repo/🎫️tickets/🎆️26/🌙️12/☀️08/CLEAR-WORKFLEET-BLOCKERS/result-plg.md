# Lane PLG result (12/12 00:40)

## Done
- generation3d: `semio-s-artifact-stdio-gltf` E0599. `ArtifactExecutable::from_function_pointer` no longer exists in the stdio contract; the three gltf mutation executables now use `ArtifactExecutable::named` (as idml does) in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🦀️.rs`.
- wfc bitmap: E0463 `semio_os_kernel` was already fixed by a peer's uncommitted `semio-os-kernel = { workspace = true }` in the fill crate Cargo.toml (not edited by PLG).
- wfc bitmap `--tests` errors fixed: schema mutations unit test `store::ArtifactOperationTargets` -> `protocol::ArtifactOperationTargets`; host inferences test used private `job.stage`/`job.progress()` from the shrinks crate -> new public `BitmapInferenceJob::stall_report()`.

## Verified-by
- generation3d `check --keep-going --workspace`: exit 0.
- bitmap `check --keep-going --workspace`: exit 0.

## Not done
- generation3d `--workspace --tests`: exit 101, ~114 errors of pre-existing test-code API drift in many crates (RetainedWorkOutcome/RetainedWorkPoll API, arity changes, missing `semio_s_artifact_procedural_3d_testkit`, `start_original`); not fixed (out of scope, needs its own lane).
- bitmap `--workspace --tests` rerun after my fixes: exit 101 only from `semio-framework-dsl-record-receiving-owned` (missing `semio_framework_io_control`, a framework crate outside this lane); bitmap's own 3 test errors were not re-confirmed gone because the build stopped at that dependency.
