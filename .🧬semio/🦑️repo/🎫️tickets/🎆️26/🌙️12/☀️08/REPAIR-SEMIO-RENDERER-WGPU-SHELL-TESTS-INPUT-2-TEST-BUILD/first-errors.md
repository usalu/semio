# 🩹 First Errors of `semio-renderer-wgpu-shell-tests-input-2` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T10:17:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-browser-output -p semio-renderer-wgpu-shell-tests-chrome-5 -p semio-renderer-wgpu-shell-tests-chrome-4 -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-frame-tests-1 -p semio-renderer-wgpu-shell-tests-input-1 -p semio-renderer-wgpu-shell-tests-input-2 -p semio-renderer-wgpu-shell-tests-input-3 -p semio-renderer-wgpu-shell-view-chrome -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-media-presenter -p semio-renderer-wgpu-shell-prefs -p semio-renderer-wgpu-media-slots -p semio-renderer-wgpu-video-render-host -p semio-renderer-wgpu-scene-canvas2d -p semio-renderer-wgpu-host-winit -p semio-renderer-media-native -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-engine-board -p semio-renderer-wgpu-shell-commands -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-kernel-pool -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs:513)

```text
error[E0277]: the trait bound `store::LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs:513:23
    |
513 |         label: "Test".into(),
    |                       ^^^^ the trait `From<&str>` is not implemented for `store::LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<store::LocalizedLabel>`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs:572)

```text
error[E0277]: the trait bound `store::LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs:572:25
    |
572 |         label: "Plugin".into(),
    |                         ^^^^ the trait `From<&str>` is not implemented for `store::LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<store::LocalizedLabel>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs:604)

```text
error[E0277]: the trait bound `store::LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs:604:25
    |
604 |         label: "Plugin".into(),
    |                         ^^^^ the trait `From<&str>` is not implemented for `store::LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<store::LocalizedLabel>`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-shell-shortcuts-palette/🦀️.rs:176)

```text
error[E0599]: no associated function or constant named `default` found for struct `semio_framework::ViewModel` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-shell-shortcuts-palette/🦀️.rs:176:77
    |
176 |     let mut request = WorkspacePasteRequest::capture(invocation, ViewModel::default(), 12, surface).unwrap();
    |                                                                             ^^^^^^^ associated function or constant not found in `semio_framework::ViewModel`
    |
note: if you're trying to build a new `semio_framework::ViewModel`, consider using `semio_framework::ViewModel::new` which returns `semio_framework::ViewModel`
   --> 🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/📦️packages/🦀️rust/../../🦀️.rs:196:5
    |
196 |     pub fn new(locale: Locale, terminology: Terminology) -> Self {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-shell-shortcuts-palette/🦀️.rs:202)

```text
error[E0599]: no associated function or constant named `default` found for struct `semio_framework::ViewModel` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-shell-shortcuts-palette/🦀️.rs:202:38
    |
202 |         assert_eq!(view, &ViewModel::default());
    |                                      ^^^^^^^ associated function or constant not found in `semio_framework::ViewModel`
    |
note: if you're trying to build a new `semio_framework::ViewModel`, consider using `semio_framework::ViewModel::new` which returns `semio_framework::ViewModel`
   --> 🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/📦️packages/🦀️rust/../../🦀️.rs:196:5
    |
196 |     pub fn new(locale: Locale, terminology: Terminology) -> Self {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
