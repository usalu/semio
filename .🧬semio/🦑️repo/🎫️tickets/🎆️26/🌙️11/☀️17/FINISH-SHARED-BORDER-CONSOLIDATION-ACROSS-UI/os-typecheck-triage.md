# OS TypeScript typecheck

The canonical TypeScript process exceeded its heap on the full OS configuration. The first three 160-root batches also exceeded their 1.85 GB worker limit. The current published Wasm declarations were available and mapped in the ticket-local configuration.

The ticket-local TypeScript native preview, version 7.0.0-dev.20260707.2, completed the full OS pass and its imported sources. Its first report contained 1,128 diagnostic lines. It found 537 in the renderer, 173 in the OS store, 153 in OS dev tooling, 146 in plugin modules, and 40 in repo tooling. Much of that output is in test fixtures, and the preview compiler is an additional diagnostic source. Each edited area uses the repository TypeScript compiler and its focused tests for confirmation.

The second snapshot contained 956 diagnostics, including 411 renderer, 162 store, 142 dev tooling, and 131 plugin diagnostics. Thirty-plus remaining diagnostics on production paths came from the imported repository library. The snapshots span concurrent edits in the shared worktree. The later snapshot found a removed contribution helper still re-exported by the package facade, a missing terrain story locale, and a Vite listener passing an input recheck in place of its projection data. Those paths were fixed and checked locally after the snapshot.

The third snapshot contained 926 diagnostics across the configuration and its dependencies. It reported no diagnostics on renderer production or story paths. The subsequent snapshot contained 1,162 diagnostics across the shared tree, including production renderer errors such as a crash during canvas fit and missing arguments on archive reads. The browser folder capture clients and handlers accounted for 68 diagnostics while their wire variants and public route were absent. A later working-tree snapshot reported 1,152 diagnostics. Focused checks confirmed individual repairs after those snapshots, including the shell locale catalog after its canonical type changed.

## Confirmed repairs

- [Draw schema and portable catalog contracts](portable-catalog-types-current.md)
- [WGPU worker reload, linked artifacts, and Hub discovery](worker-preview-fixes.md)
- [WGPU response receipt and spawned job cancellation](wgpu-receipt-job-types-current.md)
- [Browser archive and custody test contracts](browser-store-custody-tests.md)
- [Animated glTF rig instance offsets](gltf-rig-offset-current.md)
- [Canonical browser writer and hosted contribution ownership](browser-writer-and-contribution-current.md)
- [Native build admission and cleanup witnesses](native-build-contracts-current.md)
- [Host-effects fixture contracts](host-effects-fixtures-current.md)
- [Terrain locale and mounted controls](terrain-current.md)
- [Vite service input ownership](vite-service-input-modes-current.md)
- [Build, scheduler, and resident capacity contracts](repo-build-contracts-current.md)
- [Canvas fit and interrupted-run notices](canvas-fit-and-shell-status-current.md)
- [Shared shell chrome locales](shell-chrome-locales.md)
- [Unwired folder capture protocol](folder-capture-protocol-audit.md)

The complete canonical OS typecheck and the outstanding diagnostics remain open. No repository dependency was added for the preview compiler.
