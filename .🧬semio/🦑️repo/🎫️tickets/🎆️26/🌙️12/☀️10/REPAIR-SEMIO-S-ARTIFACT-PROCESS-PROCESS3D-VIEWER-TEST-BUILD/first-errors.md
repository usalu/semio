# 🩹 First Errors of `semio-s-artifact-process-process3d-viewer` (tests)

Workspace `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-10T00:31:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml --jobs 1 -p semio-s-artifact-process-process3d-wasm -p semio-s-artifact-process-process3d-config -p semio-s-artifact-process-process3d-modes -p semio-s-artifact-process-process3d-commands -p semio-s-artifact-process-process3d-presence -p semio-s-artifact-process-process3d-panels -p semio-s-artifact-process-process3d-editor -p semio-s-artifact-process-process3d-harness -p semio-s-artifact-process-process3d-kit -p semio-s-artifact-process-process3d-viewer -p semio-s-artifact-process-process3d-examples -p semio-s-artifact-process-process3d-io -p semio-s-artifact-process-process3d-inferences -p semio-s-artifact-process-process3d-model -p semio-s-artifact-process-process3d-model-diff -p semio-s-artifact-process-process3d-mut-machines -p semio-s-artifact-process-process3d-mutations -p semio-s-artifact-process-process3d-mut-steps -p semio-s-artifact-process-process3d-mut-stock -p semio-s-artifact-process-process3d-reference-solids -p semio-s-artifact-process-process3d -p semio-s-artifact-process-process3d-host`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/../../🧵️copy-work/🧪️tests/🔬️unit/🦀️.rs:28)

```text
error[E0063]: missing field `window_config` in initializer of `semio_plugin::ArtifactReservedToolJobRequest<ViewerApp<Process3dViewer>>`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/../../🧵️copy-work/🧪️tests/🔬️unit/🦀️.rs:28:54
   |
28 |         let mut request = source.turn(grant, |cx| Ok(ArtifactReservedToolJobRequest::<App> {
   |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `window_config`
```
