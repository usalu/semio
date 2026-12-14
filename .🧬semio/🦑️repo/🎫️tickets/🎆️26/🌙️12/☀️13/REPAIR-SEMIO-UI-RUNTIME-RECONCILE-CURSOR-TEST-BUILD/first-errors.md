# 🩹 First Errors of `semio-ui-runtime-reconcile-cursor` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:54:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-ui-wgpu-layout -p semio-ui-wgpu-layout-laws -p semio-ui-wgpu-widget-kit -p semio-ui-wgpu-light -p semio-ui-layout -p semio-ui-declaration -p semio-ui -p semio-ui-text -p semio-ui-border-presentation -p semio-ui-render-shader-contract -p semio-ui-backend-vulkan -p semio-ui-backend-metal -p semio-ui-backend-webgpu -p semio-ui-backend-d3d12 -p semio-ui-render -p semio-ui-render-packet -p semio-ui-render-device -p semio-ui-render-interaction -p semio-ui-render-text -p semio-ui-host -p semio-ui-host-tests -p semio-ui-raster-owner -p semio-ui-runtime-reconcile-cursor -p semio-ui-runtime-reconcile`

## Error 1 (🔨️modules/🖱️ui/🧠️runtime/⏭️cursor/📦️packages/🦀️rust/../../../🧪️tests/🔬️cursor-unit/🦀️.rs:102)

```text
error[E0599]: no variant, associated function, or constant named `DocumentAssembly` found for enum `semio_ui_runtime_reconcile_primitives::SurfaceReconcileFault` in the current scope
   --> 🔨️modules/🖱️ui/🧠️runtime/⏭️cursor/📦️packages/🦀️rust/../../../🧪️tests/🔬️cursor-unit/🦀️.rs:102:62
    |
102 | ...ssert_eq!(fault, Some(SurfaceReconcileFault::DocumentAssembly(ui_contract::UiDocumentAssemblyErrorKind::DuplicateNode))); }
    |                                                 ^^^^^^^^^^^^^^^^ variant, associated function, or constant not found in `semio_ui_runtime_reconcile_primitives::SurfaceReconcileFault`
```
