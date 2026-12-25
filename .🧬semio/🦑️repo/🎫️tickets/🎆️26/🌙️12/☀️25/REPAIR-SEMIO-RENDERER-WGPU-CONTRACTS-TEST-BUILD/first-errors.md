# 🩹 First Errors of `semio-renderer-wgpu-contracts` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m20 at 2026-12-25T11:28:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-doors -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-pending-raster`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🧪️birth.rs:4)

```text
error[E0432]: unresolved import `semio_framework_value_testing_effect_bank`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🧪️birth.rs:4:5
  |
4 | use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_testing_effect_bank`
  |
  = help: if you wanted to use a crate named `semio_framework_value_testing_effect_bank`, use `cargo add semio_framework_value_testing_effect_bank` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🧪️birth.rs:8)

```text
error[E0433]: cannot find module or crate `semio_framework_value_testing_allocator` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🧪️birth.rs:8:42
  |
8 | ...p)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(g,work,|effect|{let before=effect.performed_...
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_testing_allocator`
  |
help: there is a crate or module with a similar name
  |
8 -  let g=grant(d);let ((poll,marker),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(g,work,|effect|{let before=effect.performed_work();let result=f(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));
8 +  let g=grant(d);let ((poll,marker),heap)=semio_framework_value_native_storage::observe_retirement_allocations(||bank.run(g,work,|effect|{let before=effect.performed_work();let result=f(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));
  |
```
