# WASM declaration ownership audit

The four TS2307 diagnostics in 0305 are imports in the production dev host WASM bindings loader. They are generated package inputs. The renderer test config aliases surface and editor to a Vite stub and installs a Flow stub plugin: those aliases let tests run without real engines, but do not validate production packages or types.

| Specifier | Production producer target | Declared generated type |
| --- | --- | --- |
| @semio-tech/framework-surface-rs | @semio-tech/framework-surface-rs:wasm | 🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/🕸️bindings/framework_surface.d.ts |
| @semio-tech/framework-editor-rs | @semio-tech/framework-editor-rs:wasm | 🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust/pkg/framework_editor.d.ts |
| @semio-tech/flow-core | semio-framework-os-flow-browser-package:wasm | 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/🕸️bindings/flow_core.d.ts |
| @semio-tech/flow-core/🌐️flow-browser.js | same Flow producer | 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/🕸️bindings/🌐️browser/🟦️.d.ts |

Each target declares its exact metadata.semio.wasmPackageSourceV1.compileOutputs in its 📋️project.json. Surface and editor produce wasm-bindgen JS and declarations through buildAdmittedWasmWebV1. Flow owns the source crate 🌊️flow/📦️packages/🦀️rust and its browser-package wasm target bundles and publishes the package, including generated core types and its separately projected browser declaration. The Flow bindings package manifest has explicit types exports for both imports. The schema-projected browser declaration under 🌊️flow/🕸️wasm/🌐️browser/📝️declaration/🤖️generated/🟦️.d.ts is present in source; it alone does not provide the core wasm-bindgen declaration or prove the package is published.

At audit time the checked-out generated binding directories are absent. Surface and editor have local wasm receipt records whose content-addressed directories currently contain the respective declarations; this is existence only, not a freshness or type correctness proof. The Flow browser-package wasm receipt is absent. A plain compiler invocation resolving only workspace paths therefore cannot be treated as a production declaration check. The repo typecheck implementation discovers missing imports from producer metadata, resolves declared paths from live output or the receipt store, asks missing producer targets to settle, and retries with the generated declaration paths. It may build an absent producer, particularly Flow, so it is not a no-build operation. Cache or receipt state may change concurrently.

For lightweight source-only validation after capacity permits, the repo test-file route for 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧪️tests/🏭️generated-owners/🟦️.ts verifies producer discovery against a fixture and independent Python oracle without compiling WASM; it does not prove live outputs or declarations. Flow semio-framework-os-flow-browser-package:declarations validates its schema, runtime and projected package declaration, but uses withFlowBrowserPackageV1 and can require production of the package, so it is not guaranteed build-free. The full relevant check is repo MCP typecheck on the loader after the three producer artifacts are available; allow generation or settling as needed and inspect its output and producer freshness. A successful stubbed Vitest run is not that check.

Read-only inspection only; no build or test was run for this audit.
