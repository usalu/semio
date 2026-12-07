# Layout progress and verification

Updated 6 December 2026 at 13:38 CET. The Layout goal and ticket are open.

## Verified progress

- Repo published and described the Layout WASM from sealed source `56be01b39975`. All 1,022 units and 11 stages passed. The browser gate verified the runtime bytes, descriptor, bridge and worker against the same 23-file source proof before launch.
- Chromium reached the actual Editor and Viewer canvases with Vite HMR off. Copy replaced the previous fragment. Editor Transfer downloaded STEP. Viewer Fidelity matched all 144 authored text pixels and both chart colors exactly between Editor Preview and Viewer. Viewer Camera physically panned and zoomed the chart. The final console assertions for Viewer Fidelity and Viewer Camera exposed separate issues, so those journeys remain incomplete.
- The focused native Viewer test passed for page commands affecting only the addressed window. The Viewer test package compiled successfully on a newer sealed source snapshot. The mounted tree-drag ordering fixture passed through repo after fixing source-first pointer release. Six media-oracle checks, three page-refresh checks, five window-input vectors and seven download-wait fixtures passed. The counts apply to those focused checks.

## Problems and fixes

- Shared edits triggered Vite reloads during the first browser run. HMR-off reruns reached the live interface and exposed failures at distinct interaction boundaries.
- The Page dropdown could show the requested page while its canvas stayed on the previous page. The direct browser actor now requests refresh for the acknowledged `setActivePage` action. The checks wait for the addressed window’s published page. A different Preview isolation failure counted 24 focus-border pixels. The Viewer restore witness counted window chrome and options overlay. The tests now compare canvas paint for these assertions.
- Viewer camera gestures worked but passive hover sent an undeclared editing action. The renderer now limits canvas pointer dispatch to the actions declared by the addressed window and keeps its camera lane independent. Blueprint also explicitly owns catalogue drag previews, and both read-only canvases skip catalogue event handlers.
- Paste was refused when Store asked for ordinary close demands while an original recovery loan was still active. The Store route now covers the normal edit-close phase. Native execution and a fresh browser run remain pending.
- IDML export rejected the demo’s canonical `box` text wrap mode. The IDML writer and reader now agree on the Editor’s `none`, `box` and `contour` vocabulary. The browser check reports interchange refusals immediately. The native round-trip and browser download still need to run.
- Viewer Fidelity passed pixel checks but observed one Editor retirement error after switching roles. The failure identifies the original close continuation’s callback. The next fidelity run uses the existing runtime diagnostics switch to capture the underlying cause. The linked export and linked placement also have new diagnostics pending real-browser receipts.

## Next milestones and timing

- The next checkpoint is the selection run and linked diagnostics against the current published build, followed by a fresh sealed publication and the queued Editor, Viewer, clipboard and linked journeys. Selection reached the browser and found an empty Artifact tree after panel reopening and focus change. The driver now records each boundary independently. The published React trial reached activation under repo’s authorized root command. The shared actor host–guest contract had changed since the old Layout build, so activation refused it. Both runners tied to that build were stopped so the queued republish can proceed. Normal acceptance retains managed preparation as startup fallback. The fresh publication waits for both old-build checks so their served inputs stay stable.
- The native Store, Viewer, painted archive and IDML tests are active or queued under repo’s scheduler. The painted archive unlocks the real Viewer drawing journey. Native clipboard mounting and platform execution, and production original-asset ingestion through Package export, remain completion gates.
- The current estimate is another browser checkpoint by 14:00 CET if the linked probes reach their interaction boundaries without a cold-start delay. A full-goal finish time is still uncertain. Native compilation and production original-asset integration have no reliable end times yet.

## Agents and machine resources

- The coordinator handles browser integration. Terra High lanes cover native Viewer verification and the original-asset path. The Terra Low export and paint audits returned concrete repro evidence. Four sessions including the coordinator were active during the last four-way split. Local builds and Chromium use managed repo capacity.
- At 13:10 CET the machine had 10 cores, 16 GiB RAM, 3.0 GB available, 2.0 GB of swap in use and load 9.15. Memory pressure was elevated. The scheduler admitted native compilation and browser work with a 2 GiB floor. The fleet scheduler may take eligible compiler units. The mounted Canvas2d check fell back locally after the fleet request upload timed out. Its first run passed 32 assertions and exposed an unsupported test event helper. The corrected managed rerun passed all 33 tests, including the read-only catalogue input check. Repo fell back locally after an HTTP 503 from the fleet content store. More simultaneous full builds would compete for that same memory.

[Window page refresh](layout-window-page-refresh.md) · [Viewer canvas verification](layout-viewer-canvas-verification.md) · [Store recovery](layout-paste-store-recovery.md) · [Catalogue release](layout-catalogue-release-ownership.md) · [Linked browser verification](layout-linked-browser-verification.md) · [IDML and Viewer diagnostics](layout-idml-viewer-diagnostics.md) · [Package address verification](layout-package-address-verification.md) · [Artifact panel reopening](layout-artifact-panel-reopen.md) · [Browser publication startup](layout-browser-publication-startup.md)
