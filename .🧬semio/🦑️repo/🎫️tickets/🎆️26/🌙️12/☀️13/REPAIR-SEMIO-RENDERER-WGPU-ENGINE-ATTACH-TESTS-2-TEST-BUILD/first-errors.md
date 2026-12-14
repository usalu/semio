# 🩹 First Errors of `semio-renderer-wgpu-engine-attach-tests-2` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T03:44:07Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-contracts -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-runtime-mailbox-tests -p semio-renderer-wgpu-shell-view-chrome-overlays -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-program-exchange`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪜️engine-attach-tests-2/📦️packages/🦀️rust/../.././../../../🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🧲️marquee-and-navigator-laws/🦀️.rs:402)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑🎨engine/🎯️targets/🧊️wgpu/🪜️engine-attach-tests-2/📦️packages/🦀️rust/../.././../../../🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🧲️marquee-and-navigator-laws/navigator-overlay.json`: No such file or directory (os error 2)
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪜️engine-attach-tests-2/📦️packages/🦀️rust/../.././../../../🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🧲️marquee-and-navigator-laws/🦀️.rs:402:47
    |
402 |     let fixture: Value = serde_json::from_str(include_str!("navigator-overlay.json")).unwrap();
    |                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
