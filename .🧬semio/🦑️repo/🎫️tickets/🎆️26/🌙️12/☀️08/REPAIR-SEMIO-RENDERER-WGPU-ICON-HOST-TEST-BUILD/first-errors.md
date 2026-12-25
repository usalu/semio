# 🩹 First Errors of `semio-renderer-wgpu-icon-host` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m20 at 2026-12-25T10:59:24Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-engine-board -p semio-renderer-wgpu-shell-commands -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-kernel-pool -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1 -p semio-renderer-wgpu-host-base -p semio-renderer-wgpu-shell-state -p semio-renderer-wgpu-ui-engine-focus -p semio-renderer-wgpu-frame-job -p semio-renderer-wgpu-icon-host -p semio-renderer-wgpu-scene-text-vfs -p semio-renderer-wgpu-shell-doc-open -p semio-renderer-wgpu-shell-docs -p semio-renderer-wgpu-surface-lane -p semio-renderer-wgpu-shell-directory -p semio-renderer-wgpu-shell-vocab -p semio-renderer-wgpu-kernel-protocol -p semio-renderer-wgpu -p semio-renderer-wgpu-runtime-mailbox -p semio-renderer-wgpu-mailbox-core -p semio-renderer-wgpu-scene-feeds -p semio-renderer-wgpu-render-snapshot -p semio-renderer-wgpu-frame-presentation`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/../../../🧱️elements/🖼️IconRenderHost/🎯️targets/🧊️wgpu/../../🧪️tests/🔬️wgpu-unit/🦀️.rs:8)

```text
error[E0432]: unresolved import `semio_framework_canvas::OwnedRuntimeAssets`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/../../../🧱️elements/🖼️IconRenderHost/🎯️targets/🧊️wgpu/../../🧪️tests/🔬️wgpu-unit/🦀️.rs:8:30
  |
8 | use semio_framework_canvas::{OwnedRuntimeAssets, RuntimeAsset, RuntimeAssetsInstallError};
  |                              ^^^^^^^^^^^^^^^^^^ no `OwnedRuntimeAssets` in the root
  |
help: a similar name exists in the module
  |
8 - use semio_framework_canvas::{OwnedRuntimeAssets, RuntimeAsset, RuntimeAssetsInstallError};
8 + use semio_framework_canvas::{RuntimeAssets, RuntimeAsset, RuntimeAssetsInstallError};
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../🧪️tests/🔬️wgpu-icon-render/🦀️.rs:85)

```text
error[E0599]: no method named `transform_point_m` found for struct `Mat4` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/💠️icon-host/../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/../../../🧪️tests/🔬️wgpu-icon-render/🦀️.rs:85:39
   |
85 |                     let world = model.transform_point_m(ui_scene::math::Vec3 { x, y, z });
   |                                       ^^^^^^^^^^^^^^^^^
   |
  --> 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧮️algebra/🦀️.rs:66:7
   |
   = note: the method is available for `Mat4` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Mat4Math` which provides `transform_point_m` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_ui_scene::math::Mat4Math;
   |
help: there is a method `transform_point` with a similar name
   |
85 -                     let world = model.transform_point_m(ui_scene::math::Vec3 { x, y, z });
85 +                     let world = model.transform_point(ui_scene::math::Vec3 { x, y, z });
   |
```
