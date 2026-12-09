# 🩹 First Errors of `semio-renderer-wgpu-ui-engine` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T20:25:26Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-hub-contracts -p semio-renderer-wgpu-thread-isolation -p semio-renderer-wgpu-engine-attach -p semio-renderer-wgpu-host-plumbing -p semio-renderer-wgpu-native-probe -p semio-renderer-wgpu-shell-windows -p semio-renderer-wgpu-engine-graph -p semio-renderer-wgpu-shell-input -p semio-renderer-wgpu-canvas2d-paint -p semio-renderer-wgpu-shell-view-paint -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-native-platform -p semio-renderer-wgpu-ui-engine -p semio-renderer-wgpu-asset-authority -p semio-renderer-wgpu-kernel-retained -p semio-renderer-wgpu-shell-view-overlays -p semio-renderer-wgpu-engine-registry -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-session -p semio-renderer-wgpu-doors -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/🦀️.rs:8)

```text
error[E0432]: unresolved import `semio_renderer_wgpu_ui_engine_dump::chrome_ledger::published_accessibility_nodes_for_test`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/🦀️.rs:8:203
    |
  8 | ...e_documents, published_accessibility_nodes_for_test, seal_presented_input_candidate};
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `published_accessibility_nodes_for_test` in `chrome_ledger`
    |
note: found an item that was configured out
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔎️ui-engine-dump/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🎯️chrome-ledger/🦀️.rs:631:8
    |
630 | #[cfg(any(test, feature = "testkit"))]
    |          --------------------------- the item is gated here
631 | pub fn published_accessibility_nodes_for_test(window_id: &str) -> Vec<ui_contract::AccessibilityProjectionNode> {
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/🦀️.rs:91)

```text
error[E0432]: unresolved import `semio_renderer_wgpu_contracts::TEST_UI_ENGINE_LOCALE`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/🦀️.rs:91:9
   |
91 | pub use semio_renderer_wgpu_contracts::TEST_UI_ENGINE_LOCALE;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------------------
   |                                        |
   |                                        no `TEST_UI_ENGINE_LOCALE` in the root
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/📋️receipts-drop-and-clipboard/🦀️.rs:51)

```text
error[E0425]: cannot find function `write_os_clipboard` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/📋️receipts-drop-and-clipboard/🦀️.rs:51:17
    |
 51 |                 write_os_clipboard(text, input);
    |                 ^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👆️ui-engine-focus/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/🎬️scene-intents-and-clipboard/🦀️.rs:495:1
    |
495 | pub fn write_owned_os_clipboard(text:String,input:&mut semio_ui_wgpu_input::InputState<ActionDescriptor>){
    | --------------------------------------------------------------------------------------------------------- similarly named function `write_owned_os_clipboard` defined here
    |
help: a function with a similar name exists
    |
 51 |                 write_owned_os_clipboard(text, input);
    |                        ++++++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/📋️receipts-drop-and-clipboard/🦀️.rs:305)

```text
error[E0425]: cannot find function `read_os_clipboard` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖱️ui-engine/📦️packages/🦀️rust/../../../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/📋️receipts-drop-and-clipboard/🦀️.rs:305:22
    |
305 |     let Some(text) = read_os_clipboard() else { return };
    |                      ^^^^^^^^^^^^^^^^^ not found in this scope
```
