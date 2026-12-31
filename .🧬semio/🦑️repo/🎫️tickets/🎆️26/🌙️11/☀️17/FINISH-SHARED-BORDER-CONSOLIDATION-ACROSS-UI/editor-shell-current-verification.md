# Editor shell verification

The current pass covers command declaration and ownership, file and archive transfer ownership, undo routing, staged window lifetimes, compact prompt overflow, and shared canvas bounds. The feature reports contain the reproductions and outstanding verification for each path.

- [Command and window action routes](plugin-command-admission-current.md)
- [File and archive transfer ownership](transfer-owner.md)
- [Undo ownership](undo-command-owner-current.md)
- [App Find ownership and focus](app-find-ownership-current.md)
- [Staged actions and window retirement](staged-window-mount-current.md)
- [Shared browser geometry](ui-audit-current.md)
- [Native compute and evaluation status rows](surface-status-row-current.md)
- [Canvas scale and effect bounds](canvas-scale-effect-current.md)
- [World3d viewport textures](WORLD3D-TYPES.md)
- [Lowpoly model and UV native tests](lowpoly-model-camera.md)
- [Generated Wasm typecheck inputs](WASM-TYPECHECK-AUDIT.md)
- [OS TypeScript scan and verified repairs](os-typecheck-triage.md)
- [Surface action ownership](surface-action-owner-implementation.md)
- [NodeGraph operator form Chromium checks](editor-live-audit.md)
- [Gesture ownership and dock selection](gesture-dock-ownership-current.md)
- [Static canvas originals](canvas-original-decoder-current.md)
- [Browser writer and hosted contribution ownership](browser-writer-and-contribution-current.md)
- [Native build admission and selected output](native-build-contracts-current.md)
- [Registry discovery and descriptor admission](registry-discovery-tests-current.md)
- [Fresh component authority](fresh-component-origin-current.md)
- [Local site model and graph ownership](local-site-model-ownership.md)
- [Puzzle and generated async declarations](puzzle-current.md)
- [Terrain locale and mounted controls](terrain-current.md)
- [Host-effects fixture contracts](host-effects-fixtures-current.md)
- [Vite service input ownership](vite-service-input-modes-current.md)
- [Shared Window pane folding and scrolling in Chromium](wide-pane-current.md)
- [Site receipt activation and native TypeScript syntax](site-receipt-and-erasable-current.md)
- [Flow playground source selection](playground-source-stage-current.md)
- [Playground preflight findings](repo-preflight-current.md)
- [Build, scheduler, and resident capacity contracts](repo-build-contracts-current.md)

## Latest checks

- The combined browser scope passed 339 tests across 23 suites. It includes the command funnel, app file routing, staged dialogs, keyboard scopes, Find in moved docks and nested shells, Window pane controls, canvas display scale, and World3d texture retirement. Nine additional Dock tests and 34 contribution and fault tests passed.
- The registry and Wasm optimizer run passed 33 tests. The fresh-component origin suite passed all three tests. The local-site graph integration passed all nine clean and changed-source cases and verified that no lease state was written into the frozen checkout.
- Repository TypeScript semantic checks passed for the selected changed browser sources. A full pass with the native TypeScript preview completed and exposed broader errors across the OS and its dependencies. The complete canonical OS typecheck remains open.
- The normal React config passed 16 tests covering the canvas original port, dock selection, and release ordering. The normal WGPU browser config passed the three static original decoder tests. The terrain suite passed 90 checks across 26 files.
- The React runtime admission suite passed all 17 tests. The host-effects suite passed 47 tests. Chromium checked folding and scrolling in shared Window panes with long German labels across five geometries.
- The normal WGPU browser config passed 50 focused cases for command shortcuts, window action targeting, and World3d surface verbs.
- The portable pointer-lane fixture passed all six checks against Three.js. Its TypeScript root passed. The full native interaction suite remains open.
- Bun passed the history acceptance test, the 14 canvas and compositor tests, and all 43 document recovery library and contract tests.
- Chromium checked the compact and wide prompt at 320, 528, 640, and 1024 px and the dynamic utility reserve at 320 and 1024 px.
- Lowpoly passed seven model and eight UV native tests. Puzzle 2D's monolithic test compiled but exceeded the native linker memory limit. A narrower fixture target exists.
- Three WGPU integration attempts and one metadata-only check ended with SIGTERM before reaching the shell tests. The Puzzle retry also stopped under host memory pressure. Fleet retries found insufficient capacity and then a hub hold on test operations. Extracted Rust and SQLite checked command routing, mounted window scope, file transfers, Find ownership, canvas effects, and surface status row geometry independently. Fleet blocker `g1-m21-782` tracks native validation.
- The latest fleet sample listed two free workers with 4.1 and 4.7 GB available, below the earlier 5.5 GB admission request for the native check. The recent TypeScript snapshot still contains 926 diagnostics across the OS and its dependencies. The bounded partial-memo writer case remains open.

The monorepo-wide goal and ticket remain active. Verification outside the listed projects and target platforms remains open.
