# 🩹 First Errors of `semio-renderer-wgpu-shell-pointer` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:02:26Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-native-probe -p semio-renderer-wgpu-shell-windows -p semio-renderer-wgpu-engine-graph -p semio-renderer-wgpu-shell-input -p semio-renderer-wgpu-canvas2d-paint -p semio-renderer-wgpu-shell-view-paint -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-native-platform -p semio-renderer-wgpu-ui-engine -p semio-renderer-wgpu-asset-authority -p semio-renderer-wgpu-kernel-retained -p semio-renderer-wgpu-shell-view-overlays -p semio-renderer-wgpu-engine-registry -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-session -p semio-renderer-wgpu-doors -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:542)

```text
error[E0425]: cannot find function `resolve_tool_shortcut_id_v1` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:542:17
    |
542 | ...   resolve_tool_shortcut_id_v1(tools.iter().map(|tool| (tool.id.as_str(), tool.keys.as_deref())), &action, modifiers, false).map...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this function
    |
  3 + use semio_renderer_wgpu_shell_docs::resolve_tool_shortcut_id_v1;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:542)

```text
error[E0425]: cannot find function `resolve_tool_shortcut_id_v1` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:542:17
    |
542 | ...   resolve_tool_shortcut_id_v1(tools.iter().map(|tool| (tool.id.as_str(), tool.keys.as_deref())), &action, modifiers, false).map...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this function
    |
  3 + use semio_renderer_wgpu_shell_docs::resolve_tool_shortcut_id_v1;
    |
```
