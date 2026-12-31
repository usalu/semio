# Wasm binding resolution audit

The four TS2307 diagnostics in OS dev host ports correspond to generated artifacts, not incorrect authored export specifiers. The surface and editor workspace manifests export their respective generated JS; their wasm project metadata declares matching `.d.ts` paths. The flow browser publication manifest exports `@semio-tech/flow-core` and `@semio-tech/flow-core/🌐️flow-browser.js` with matching declaration paths. Its workspace build package is `@semio-tech/flow-core-build`; the importable package is the produced browser publication. Neither flow package nor the two Rust binding declarations currently exist at the source paths used by ordinary TypeScript resolution.

The producing commands are `repo run @semio-tech/framework-surface-rs:wasm`, `repo run @semio-tech/framework-editor-rs:wasm`, and `repo run semio-framework-os-flow-browser-package:wasm`. These are cached producer targets; they publish artifact receipts rather than guaranteeing generated bindings under the source tree. No producer was run during this read-only audit.

Current receipts identify existing release artifact directories containing all four declaration files:

- `@semio-tech/framework-surface-rs`: `.cache/b/p/m/browser/release/wasm-packages/c31d3002bfa916304f57c297/framework_surface.d.ts`.
- `@semio-tech/framework-editor-rs`: `.cache/b/p/m/browser/release/wasm-packages/901f7777ac37d0b41cc143fe/framework_editor.d.ts`.
- `@semio-tech/flow-core`: `.cache/b/p/m/browser/release/flow/flow_core.d.ts`.
- `@semio-tech/flow-core/🌐️flow-browser.js`: `.cache/b/p/m/browser/release/flow/🌐️browser/🟦️.d.ts`.

Repo's generated-input helper `🏗️build/🔬️typecheck/🏭️generated-inputs/🟦️.ts`, functions `storeDeclaration`, `typecheckPendingTargetsV1`, and `typecheckResolveDeclarationsV1`, reads project metadata and `.🧾️store/wasm.json` receipts, selects existing declarations from those directories, and supplies compiler path mappings. It runs producing targets when no corresponding declaration is present. Thus the current receipts support a cache-backed repo typecheck without fabricating source-tree files, but mere file existence does not establish freshness against current source. Direct `tsc` lacks this overlay. The previously attempted repo typecheck stalled, so an end-to-end managed cache hit was not verified here.

The World3d viewport test was corrected to await the image decoder, use a real canvas and fake timers. Direct Vitest run with the ticket config passed all five tests in the file.
