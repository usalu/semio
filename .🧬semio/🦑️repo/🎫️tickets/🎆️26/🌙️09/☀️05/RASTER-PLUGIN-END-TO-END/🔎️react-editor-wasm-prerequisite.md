# React Editor Wasm Prerequisite

The React Vite engine catalog declares surface, editor and graph for the renderer facet; the selector excludes only puzzle. The producer mapping binds each exact managed artifact path to its package `:wasm` target. `@semio-tech/framework-editor-rs` declares `wasmPackageSourceV1`, with `repo ./📜️script.ts wasm` as its producer; that script uses the admitted wasm builder and verified package consumer. The React package and composition binding include the editor dynamic import.

Raster rendering itself constructs `surface.RasterSession`, whereas `editor.EditorSession` is the text editor surface loaded on demand. The editor package is nonetheless an input of the current shared React Vite graph, so removing its producer or substituting a stub would not follow the declared build contract.

The prototype managed product `.cache/b/p/m/browser/prototype/wasm-packages/901f7777ac37d0b41cc143fe` exists and includes a 6,197,198-byte `framework_editor_bg.wasm`, JS and declarations. Its `.semio-artifact.json` identifies the editor Cargo wasm-package owner. The source project’s `.🧾️store/wasm.json` is absent; the existing files alone do not prove that the managed reader will accept their current provenance or freshness.

For the already activated Raster instance, use the existing `repo run @semio-tech/framework-os-dev:dev-raster-react-prototype --exclude-dependencies` route with its normal scoped Vite artifact reader. If that reader rejects the editor package, resolve the owner build/overlay refusal and run its declared wasm producer; do not copy generated bindings or weaken artifact custody. This audit did not launch a server or verify that the existing artifact is current.
