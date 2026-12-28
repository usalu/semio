# Catalogue and preview ownership

## What the tests reproduced

- A real Tree in one editor placed a row on the other editor's graph. A second pointer could also place that row on the original graph. The [graph cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧲️palette-drop/🧪️tests/catalogue-owners.json) now run against the actual Tree and palette hook.
- When the source cancelled a drag, World could still place its last cached payload. The [World cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🗂️catalogue-placement.json) exercise release, source cancellation and pointer cancellation using a Three.js projection.
- A native catalogue drag could outlive a Tree unmount or a rerender that replaced the controller. Both [native cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧩️component/catalogue-native.json) failed before the initiating Tree retained the original completion callback.
- World rendered a ghost in three panes where two belonged to the same shell and the third reused the identifiers in another shell. Board removed a replacement hit test when its predecessor unmounted. A transform preview also bypassed the editor scope.
- Terrain-free World previews allocated a canvas colour ramp. The layer now waits for a valid style to create a material. The World test environment supplies the connected event canvas expected by terrain readout.
- Broader renderer checks caught a spawned workbook fixture without a shell root. Its Display panel now has an explicit ownership assertion.

## Current behavior

The [Tree transfer](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧲️drag-drop/🟦️.tsx) is local to the source shell. Only its starting pointer can publish a drop. The exact release event retains the source data if the source listener ran first. Native transfers use a single native owner guard, since a browser drag has one source, and external native transfers remain available when there is no internal owner. Cancellation retires previews through owner-local listeners. The [shared preview registry](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/👻️preview-peers/🟦️.ts) groups panes by shell and controller, keeps the current mount of each host and isolates World catalogue, relocation, selection and transform previews. Standalone components without a shell share their standalone context.

## Verification

- [Chromium](catalogue-browser.cjs) used Playwright, the UI theme and the actual Tree and graph drop hook. Both directions accepted local rows and rejected foreign rows in English and German. The harness bundles a focused set of framework ports. It does not launch a full application.
- [Tree and related UI](vitest-catalogue-tree.config.ts) passed 716 checks in six files. The [full UI package](react-suite.cjs) passed 2,983 checks in 187 files.
- [Mounted editor and preview cases](vitest-catalogue.config.ts) passed 219 checks in seven files, including spawned workbook ownership. The [broader editor configuration](vitest-editor-targets.config.ts) passed 982 checks in 48 files. Counts overlap. Three.js duplicate instance and simulated 3D DOM casing warnings remain.
- [TypeScript](catalogue-types.cjs) found no diagnostics for 28 selected sources in a 4,197-file program.

## Outstanding verification

Six native handles remained live on the latest poll. The table suite was compiling dependencies, the projection job had last reported an artifact lock and the other four were waiting for machine capacity. No pending result is counted as a pass. See [panel and template verification](panel-drag-ownership.md) for the separate MCP test and compiler custody issue. These editor checks do not prove repository-wide consistency or platform parity.
