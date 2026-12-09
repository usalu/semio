# 🩹 First Errors of `semio-renderer-wgpu-scene-render` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:10:45Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-runtime-mailbox-tests -p semio-renderer-wgpu-shell-view-chrome-overlays -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-hub-first-run -p semio-renderer-camera -p semio-os-node-graph -p semio-os-node-graph-component -p semio-renderer-projected-linework -p semio-renderer-wgpu-dock-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪞️scene-render/🧪️tests/../../../../🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-virtual-file-system/🦀️.rs:272)

```text
error[E0616]: field `descriptor_column_ids` of struct `VfsSchema` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪞️scene-render/🧪️tests/../../../../🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-virtual-file-system/🦀️.rs:272:67
    |
272 |     let request = vfs_temporal_request(&schema, &visible, &schema.descriptor_column_ids, Rect::new(0.0, 0.0, 400.0, 200.0), 24.0, 0...
    |                                                                   ^^^^^^^^^^^^^^^^^^^^^ private field
```
