# 🩹 First Errors of `semio-renderer-wgpu-engine-attach-tests` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T21:19:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-runtime-mailbox-tests -p semio-renderer-wgpu-shell-view-chrome-overlays -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-hub-first-run -p semio-renderer-camera`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:2)

```text
error[E0425]: cannot find type `UiComponentSceneNode` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:2:96
  |
2 | ...put::InputState<ActionDescriptor>, scene: &UiComponentSceneNode, action: &str) -> Result<(), semio_ui_action::BoundedActionFault> {
  |                                               ^^^^^^^^^^^^^^^^^^^^ not found in this scope
  |
help: consider importing this struct
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
  |
9 +     use semio_ui_declaration::ui::UiComponentSceneNode;
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:180)

```text
error[E0425]: cannot find type `UiComponentSceneNode` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:180:38
    |
180 | fn canvas_world_pointer_json(scene: &UiComponentSceneNode, inner: Rect, x: f32, y: f32, extra: Value) -> Value {
    |                                      ^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this struct
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
    |
  9 +     use semio_ui_declaration::ui::UiComponentSceneNode;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:207)

```text
error[E0425]: cannot find type `UiComponentSceneNode` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:207:35
    |
207 | pub fn handle_scene_wheel(scene: &UiComponentSceneNode, bounds: Rect, x: f32, y: f32, delta: f32, ctrl: bool) -> Vec<ActionDescript...
    |                                   ^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this struct
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
    |
  9 +     use semio_ui_declaration::ui::UiComponentSceneNode;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:216)

```text
error[E0433]: cannot find type `SurfaceKind` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:216:9
    |
216 |         SurfaceKind::Table => {
    |         ^^^^^^^^^^^ use of undeclared type `SurfaceKind`
    |
help: consider importing this enum
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
    |
  9 +     use semio_ui_declaration::ui::SurfaceKind;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:221)

```text
error[E0433]: cannot find type `SurfaceKind` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:221:9
    |
221 |         SurfaceKind::TextEditor => Vec::new(),
    |         ^^^^^^^^^^^ use of undeclared type `SurfaceKind`
    |
help: consider importing this enum
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
    |
  9 +     use semio_ui_declaration::ui::SurfaceKind;
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:222)

```text
error[E0433]: cannot find type `SurfaceKind` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:222:9
    |
222 |         SurfaceKind::VirtualFileSystem => {
    |         ^^^^^^^^^^^ use of undeclared type `SurfaceKind`
    |
help: consider importing this enum
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
    |
  9 +     use semio_ui_declaration::ui::SurfaceKind;
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:227)

```text
error[E0433]: cannot find type `SurfaceKind` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:227:9
    |
227 |         SurfaceKind::Canvas2d => {
    |         ^^^^^^^^^^^ use of undeclared type `SurfaceKind`
    |
help: consider importing this enum
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
    |
  9 +     use semio_ui_declaration::ui::SurfaceKind;
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:236)

```text
error[E0433]: cannot find type `SurfaceKind` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../../../../🧱️elements/🎞️Scenes/🧪️tests/🧊️wgpu-standalone/🦀️.rs:236:9
    |
236 |         SurfaceKind::Paint2d => {
    |         ^^^^^^^^^^^ use of undeclared type `SurfaceKind`
    |
help: consider importing this enum
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧷️engine-attach-tests/📦️packages/🦀️rust/../../🦀️.rs:9:5
    |
  9 +     use semio_ui_declaration::ui::SurfaceKind;
    |
```
