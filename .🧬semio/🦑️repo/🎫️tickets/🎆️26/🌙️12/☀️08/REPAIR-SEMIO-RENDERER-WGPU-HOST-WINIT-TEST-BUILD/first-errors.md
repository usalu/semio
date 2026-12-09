# 🩹 First Errors of `semio-renderer-wgpu-host-winit` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T10:17:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-browser-output -p semio-renderer-wgpu-shell-tests-chrome-5 -p semio-renderer-wgpu-shell-tests-chrome-4 -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-frame-tests-1 -p semio-renderer-wgpu-shell-tests-input-1 -p semio-renderer-wgpu-shell-tests-input-2 -p semio-renderer-wgpu-shell-tests-input-3 -p semio-renderer-wgpu-shell-view-chrome -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-media-presenter -p semio-renderer-wgpu-shell-prefs -p semio-renderer-wgpu-media-slots -p semio-renderer-wgpu-video-render-host -p semio-renderer-wgpu-scene-canvas2d -p semio-renderer-wgpu-host-winit -p semio-renderer-media-native -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-engine-board -p semio-renderer-wgpu-shell-commands -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-kernel-pool -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/🧰️fixtures/../../../../🧪️tests/🎟️original-turn/🦀️.rs:84)

```text
error[E0433]: cannot find module or crate `ui_contract` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/🧰️fixtures/../../../../🧪️tests/🎟️original-turn/🦀️.rs:84:40
   |
84 |         let fixture=FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
   |                                        ^^^^^^^^^^^ use of unresolved module or unlinked crate `ui_contract`
   |
   = help: if you wanted to use a crate named `ui_contract`, use `cargo add ui_contract` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:65)

```text
error[E0061]: this function takes 1 argument but 0 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:65:12
    |
 65 |     while !OsHostRetirement::close_abandoned_step() {
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-- argument #1 of type `&mut StepContext<'_>` is missing
    |
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/🦀️.rs:969:12
    |
969 |     pub fn close_abandoned_step(_cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    |            ^^^^^^^^^^^^^^^^^^^^ ---------------------------------------------
help: provide the argument
    |
 65 |     while !OsHostRetirement::close_abandoned_step(/* &mut StepContext<'_> */) {
    |                                                   ++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:65)

```text
error[E0600]: cannot apply unary operator `!` to type `Result<bool, OriginalTurnFailure>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:65:11
    |
 65 |     while !OsHostRetirement::close_abandoned_step() {
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
    |
note: `Result<bool, OriginalTurnFailure>` does not implement `Not`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/result.rs:557:1
    |
557 | pub enum Result<T, E> {
    | ^^^^^^^^^^^^^^^^^^^^^ `Result<bool, OriginalTurnFailure>` is defined in another crate
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:592)

```text
error[E0609]: no field `payload` on type `&NativeAssetHandoff`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:592:117
    |
592 | ...ge request owner").owner().received_bytes(), handoff.payload.as_ref().map_or(0, semio_framework_job_payload::RetainedJobPayload:...
    |                                                         ^^^^^^^ unknown field
    |
    = note: available fields are: `fetch`, `seal`, `reject`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:597)

```text
error[E0609]: no field `payload` on type `&NativeAssetHandoff`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:597:149
    |
597 | ...efore close").as_ref().is_some_and(|handoff| handoff.payload.is_some());
    |                                                         ^^^^^^^ unknown field
    |
    = note: available fields are: `fetch`, `seal`, `reject`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:602)

```text
error[E0609]: no field `payload` on type `&NativeAssetHandoff`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust/../../../🏠️os-host/../../../🧪️tests/🧊️wgpu-os-host-standalone/🦀️.rs:602:147
    |
602 | ...after close").as_ref().is_some_and(|handoff| handoff.payload.is_some());
    |                                                         ^^^^^^^ unknown field
    |
    = note: available fields are: `fetch`, `seal`, `reject`
```
