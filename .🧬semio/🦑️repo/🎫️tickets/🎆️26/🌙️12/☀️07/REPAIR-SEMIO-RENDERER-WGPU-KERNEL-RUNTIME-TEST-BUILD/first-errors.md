# 🩹 First Errors of `semio-renderer-wgpu-kernel-runtime` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:10:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-runtime-mailbox-tests -p semio-renderer-wgpu-shell-view-chrome-overlays -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-hub-first-run -p semio-renderer-camera -p semio-os-node-graph -p semio-os-node-graph-component -p semio-renderer-projected-linework -p semio-renderer-wgpu-dock-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧠️kernel-runtime/../../../🧪️tests/🔬️wgpu-renderer-kernel-runtime-semantic-document/🔒️close-registry-and-queue-shutdown/🦀️.rs:61)

```text
error[E0599]: no associated function or constant named `new` found for struct `semio_renderer_wgpu_kernel_protocol::CreateAppRequestOwner` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧠️kernel-runtime/../../../🧪️tests/🔬️wgpu-renderer-kernel-runtime-semantic-document/🔒️close-registry-and-queue-shutdown/🦀️.rs:61:76
   |
61 | ...estOwner::new(PathBuf::from("path"), "plugin".to_string(), "app".to_string(), "schema".to_string()), purpose: semio_framework::ke...
   |              ^^^ associated function or constant not found in `semio_renderer_wgpu_kernel_protocol::CreateAppRequestOwner`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧠️kernel-runtime/../../../🧪️tests/🔬️wgpu-renderer-kernel-runtime-semantic-document/🔒️close-registry-and-queue-shutdown/🦀️.rs:98)

```text
error[E0599]: no associated function or constant named `new` found for struct `semio_renderer_wgpu_kernel_protocol::CreateAppRequestOwner` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧠️kernel-runtime/../../../🧪️tests/🔬️wgpu-renderer-kernel-runtime-semantic-document/🔒️close-registry-and-queue-shutdown/🦀️.rs:98:43
   |
98 |     let owner = || CreateAppRequestOwner::new(PathBuf::from("path"), "ext".to_string(), "app".to_string(), "schema".to_string());
   |                                           ^^^ associated function or constant not found in `semio_renderer_wgpu_kernel_protocol::CreateAppRequestOwner`
```
