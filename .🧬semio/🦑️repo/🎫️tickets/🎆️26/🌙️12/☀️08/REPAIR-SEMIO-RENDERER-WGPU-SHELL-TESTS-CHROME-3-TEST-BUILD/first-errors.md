# 🩹 First Errors of `semio-renderer-wgpu-shell-tests-chrome-3` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:59:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-history-record-decode -p semio-os-history-file-decode-tests -p semio-os-history-record-decode-tests -p semio-os-history-testing-retirement -p semio-os-history-schema -p semio-os-spr -p semio-os-spr-laws-tests -p semio-os-channel-archive -p semio-os-channel-archive-ingress -p semio-os-channel -p semio-os-channel-tests -p semio-renderer-wgpu-native-runtime-modules -p semio-os-native-runtime-reader -p semio-renderer-wgpu-shell-history -p semio-renderer-wgpu-deadlines -p semio-renderer-wgpu-shell-async -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-engine-text -p semio-renderer-wgpu-scene-ink -p semio-renderer-wgpu-shell-tests-chrome-3 -p semio-renderer-wgpu-shell-tests-windows-2 -p semio-renderer-wgpu-shell-tests-chrome-1 -p semio-renderer-wgpu-shell-tests-chrome-2 -p semio-renderer-wgpu-browser-worker`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:46)

```text
error[E0425]: cannot find function `route_app_keybinding_v1` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:46:21
   |
46 | ...   let route = route_app_keybinding_v1(plugin_id, &app, case["activeModeId"].as_str(), &mounted, case["focusedWindowId"].as_str()...
   |                   ^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🦀️.rs:11:1
   |
11 + use semio_renderer_wgpu_shell_actions::route_app_keybinding_v1;
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:49)

```text
error[E0433]: cannot find type `AppKeybindingRouteV1` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:49:28
   |
49 | ...   ("suppressed", AppKeybindingRouteV1::Suppressed) | ("command", AppKeybindingRouteV1::Command) | ("unowned", AppKeybindingRoute...
   |                      ^^^^^^^^^^^^^^^^^^^^ use of undeclared type `AppKeybindingRouteV1`
   |
help: consider importing this enum
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🦀️.rs:11:1
   |
11 + use semio_renderer_wgpu_shell_actions::AppKeybindingRouteV1;
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:49)

```text
error[E0433]: cannot find type `AppKeybindingRouteV1` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:49:76
   |
49 | ...eV1::Suppressed) | ("command", AppKeybindingRouteV1::Command) | ("unowned", AppKeybindingRouteV1::Unowned) => {}
   |                                   ^^^^^^^^^^^^^^^^^^^^ use of undeclared type `AppKeybindingRouteV1`
   |
help: consider importing this enum
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🦀️.rs:11:1
   |
11 + use semio_renderer_wgpu_shell_actions::AppKeybindingRouteV1;
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:49)

```text
error[E0433]: cannot find type `AppKeybindingRouteV1` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:49:121
   |
49 | ...outeV1::Command) | ("unowned", AppKeybindingRouteV1::Unowned) => {}
   |                                   ^^^^^^^^^^^^^^^^^^^^ use of undeclared type `AppKeybindingRouteV1`
   |
help: consider importing this enum
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🦀️.rs:11:1
   |
11 + use semio_renderer_wgpu_shell_actions::AppKeybindingRouteV1;
   |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:50)

```text
error[E0433]: cannot find type `AppKeybindingRouteV1` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/⌨️keybinding-route-laws/🦀️.rs:50:24
   |
50 | ...   ("window", AppKeybindingRouteV1::Window(_, window_id)) => assert_eq!(Some(window_id.as_str()), expected["windowId"].as_str(), ...
   |                  ^^^^^^^^^^^^^^^^^^^^ use of undeclared type `AppKeybindingRouteV1`
   |
help: consider importing this enum
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🦀️.rs:11:1
   |
11 + use semio_renderer_wgpu_shell_actions::AppKeybindingRouteV1;
   |
```
