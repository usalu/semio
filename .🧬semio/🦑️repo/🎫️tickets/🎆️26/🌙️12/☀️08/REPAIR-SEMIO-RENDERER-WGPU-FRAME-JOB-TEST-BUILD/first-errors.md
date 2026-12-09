# 🩹 First Errors of `semio-renderer-wgpu-frame-job` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T18:35:19Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1 -p semio-renderer-wgpu-host-base -p semio-renderer-wgpu-shell-state -p semio-renderer-wgpu-ui-engine-focus -p semio-renderer-wgpu-frame-job -p semio-renderer-wgpu-icon-host -p semio-renderer-wgpu-scene-text-vfs -p semio-renderer-wgpu-shell-doc-open -p semio-renderer-wgpu-shell-docs -p semio-renderer-wgpu-surface-lane -p semio-renderer-wgpu-shell-directory -p semio-renderer-wgpu-shell-vocab -p semio-renderer-wgpu-kernel-protocol -p semio-renderer-wgpu -p semio-renderer-wgpu-runtime-mailbox -p semio-renderer-wgpu-mailbox-core -p semio-renderer-wgpu-scene-feeds -p semio-renderer-wgpu-render-snapshot -p semio-renderer-wgpu-frame-presentation -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-canvas2d-host -p semio-renderer-wgpu-ui-engine-dump`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👷️frame-job/📦️packages/🦀️rust/../../../🧵️frame-job/../../../🧪️tests/🔬️wgpu-frame-job-unit/🦀️.rs:203)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👷️frame-job/📦️packages/🦀️rust/../../../🧵️frame-job/../../../🧪️tests/🔬️wgpu-frame-job-unit/🦀️.rs:203:22
    |
203 | ...ep=run_frame_owner_turn(context,|_|{calls+=1;if turn+1==turns{ActiveFrameStep::Complete(None)}else{ActiveFrameStep::Pending}});
    |       ^^^^^^^^^^^^^^^^^^^^         --------------------------------------------------------------------------------------------- argument #2 of type `usize` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👷️frame-job/📦️packages/🦀️rust/../../../🧵️frame-job/🦀️.rs:196:4
    |
196 | fn run_frame_owner_turn(cx: &mut StepContext<'_>, opportunities: usize, mut advance: impl FnMut(&mut StepContext<'_>) -> (ActiveFra...
    |    ^^^^^^^^^^^^^^^^^^^^                           --------------------
help: provide the argument
    |
203 |             let step=run_frame_owner_turn(context, /* usize */, |_|{calls+=1;if turn+1==turns{ActiveFrameStep::Complete(None)}else{ActiveFrameStep::Pending}});
    |                                                    ++++++++++++
```
