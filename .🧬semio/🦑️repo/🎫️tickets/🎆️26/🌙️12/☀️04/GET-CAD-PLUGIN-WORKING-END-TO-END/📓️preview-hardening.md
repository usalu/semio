# CAD preview hardening

## Pages renderer

The static CAD entry mounts the framework host and a CAD guest component. The component produces world scene lanes in Rust. The browser renders those lanes in `World3dHost`, which is part of the static host bundle. The separate CAD TypeScript REPL renderer is used by tests and Storybook.

The world host created a complete temporary vertex-picking buffer for each vertex overlay, even for an empty selection. The new overlay reads only requested, authored vertices, retains the first position for repeated IDs, and allocates only its output buffer. It exits immediately for empty selections and stops scanning once all requested IDs have been found.

The release-relevant source is `World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts` under the OS renderer elements. The baseline blob in the frozen v19 tree was `be5ccccb608bb5517b58dd91e54557b6d842b6b9`. This change can enter the host bundle without rebuilding the CAD guest.

The host regression uses JSON fixtures and a Three.js geometry oracle. Before the fix all four test cases failed on unnecessary coordinate reads. An empty selection performed 12 reads, as did a single-vertex selection. The fixed path performs zero and three reads respectively. The green run passed all eight tests across the new regression and the authored vertex and face suites.

- Red run `20261226T134137468Z-41623-s1vpyl`
- Green run `20261226T134220858Z-43501-o9ym4g`

## TypeScript CAD REPL

Sampled mesh keys could alias distinct positions, normals or topology in the Three.js geometry pool. Each mesh transfer now has its own weakly held render key. The Three.js oracle fixture compares cached renderer bounds with independently computed bounds for two meshes that previously shared the key.

Document tessellation now serializes submissions per kernel, which owns mutable model handles. It drops queued obsolete revisions and publishes completed meshes once per animation frame. A stateful React test verifies cancellation and partial display. The pre-fix test observed both initial solids submitted immediately. The canonical green test run passed both regressions against snapshot `c1f2339a449f`, with all 456 source inputs unchanged.

- Green run `20261226T133306043Z-20375-h15mpx`
- The wider renderer suite could not collect tests because the sealed source snapshot lacked the generated Semio spatial session binding. The gate failure is tracked in blocker `g1-m16-902`.
- The targeted typecheck found an overstated test double type. The hook now accepts the tessellation part of the kernel port, which removes the cast. The follow-up TypeScript run `20261226T134405258Z-48616-er2m9e` reported no diagnostics in the four requested preview files and exited on transitive workspace errors, starting with the UI content-host i18n contract.

The Pages build excludes the four TypeScript REPL renderer changes. Their pre-edit frozen bases are the repository index blobs for the renderer barrel, geometry targets, mesh transfers and canvas respectively.

- `e8bd7b56c25c0e46b1db09e211a252c10d49a977`
- `ecff2b6bf4a829008051299c62c430a292d7f49d`
- `70885537d0ca6f07de8c162eb12eae04a20f7c98`
- `895f7e6be38572614d9931121dc445223801d054`
