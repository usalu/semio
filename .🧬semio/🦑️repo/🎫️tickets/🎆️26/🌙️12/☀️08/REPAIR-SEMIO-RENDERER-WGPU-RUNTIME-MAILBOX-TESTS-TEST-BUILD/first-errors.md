# 🩹 First Errors of `semio-renderer-wgpu-runtime-mailbox-tests` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T21:19:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-runtime-mailbox-tests -p semio-renderer-wgpu-shell-view-chrome-overlays -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-hub-first-run -p semio-renderer-camera`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🚦️dispatch-cursors-frame-deferred-and-maintenance/🦀️.rs:581)

```text
error[E0433]: cannot find module or crate `semio_renderer_wgpu_ui_engine` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🚦️dispatch-cursors-frame-deferred-and-maintenance/🦀️.rs:581:9
    |
581 |     use semio_renderer_wgpu_ui_engine::retained_document_consumer::UiSurfaceToken;
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_renderer_wgpu_ui_engine`
    |
help: there is a crate or module with a similar name
    |
581 |     use semio_renderer_wgpu_ui_engine_tests::retained_document_consumer::UiSurfaceToken;
    |                                      ++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🚦️dispatch-cursors-frame-deferred-and-maintenance/🦀️.rs:580)

```text
error[E0432]: unresolved import `semio_renderer_wgpu_shell_pointer`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🚦️dispatch-cursors-frame-deferred-and-maintenance/🦀️.rs:580:9
    |
580 |     use semio_renderer_wgpu_shell_pointer::WorkspacePasteRequest;
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_renderer_wgpu_shell_pointer`
    |
help: there is a crate or module with a similar name
    |
580 -     use semio_renderer_wgpu_shell_pointer::WorkspacePasteRequest;
580 +     use semio_renderer_wgpu_shell_input::WorkspacePasteRequest;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🚦️dispatch-cursors-frame-deferred-and-maintenance/🦀️.rs:596)

```text
error[E0599]: no associated function or constant named `default` found for struct `ViewModel` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🚦️dispatch-cursors-frame-deferred-and-maintenance/🦀️.rs:596:112
    |
596 | ...on, semio_framework::ViewModel::default(), 8, UiSurfaceToken::new(1, 4)).unwrap());
    |                                    ^^^^^^^ associated function or constant not found in `ViewModel`
    |
note: if you're trying to build a new `ViewModel`, consider using `ViewModel::new` which returns `ViewModel`
   --> 🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/📦️packages/🦀️rust/../../🦀️.rs:196:5
    |
196 |     pub fn new(locale: Locale, terminology: Terminology) -> Self {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🧊️glb-world-mesh-swapchain-and-original-decoder-close/🦀️.rs:407)

```text
error: cannot construct `semio_renderer_wgpu_runtime_mailbox::RuntimeDispatchReturn<_>` with struct literal syntax due to private fields
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪤️runtime-mailbox-tests/📦️packages/🦀️rust/../../../../../🧪️tests/🔬️wgpu-renderer-async-boundary/🧊️glb-world-mesh-swapchain-and-original-decoder-close/🦀️.rs:407:16
    |
407 |     let future=RuntimeDispatchReturn{mailbox:runtime.clone(),revision:511,cursor:Some(cursor),interaction:Some(interaction)}.run();...
    |                ^^^^^^^^^^^^^^^^^^^^^
    |
    = note: ...and other private field `workspace_paste_resume` that was not provided
help: you might have meant to use the `new` associated function
    |
407 -     let future=RuntimeDispatchReturn{mailbox:runtime.clone(),revision:511,cursor:Some(cursor),interaction:Some(interaction)}.run();drop(future);
407 +     let future=RuntimeDispatchReturn::new(_, _, _, _).run();drop(future);
    |
```
