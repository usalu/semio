# Terrain and playback in the same window

## Reproduced failures and corrections

The first combined Chromium run showed the terrain controls extending 55.125 px over the playback bar in a 208 × 226 pane. The [surface layout](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️surface-controls/🟦️.tsx) lets the browser reserve the height of the actual toolbar after wrapping. The [3D host](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx) places the terrain panel or status overlays in the space above it. The previous 44 px dock allowance remains when playback leaves a terrain window. The layout uses the largest bottom clearance published by the frame or window controls.

The [terrain panel](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🖥️hud/🟦️.tsx) and [playback bar](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🎛️transport-bar/🟦️.tsx) keep their border frames stationary while the contents scroll. At 10 rem or less of available height the status rows, fold control and settings can scroll together. The [playback error](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🟦️.tsx) occupies the same toolbar slot and exposes a keyboard-focusable message. The mounted host test checks focus, status retention and toolbar removal.

A wrapped row inside a clipped group still drew a second line one pixel from the shared edge. The [border renderer](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.ts) now checks the surrounding frame when the immediate group has no border. The [nested scrolling cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/nested-scroll.json) failed at 99 px before the change. At 96 px the separate divider must remain visible. Both passed in [the compositor tests](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.test.tsx) and Chromium.

The full UI run also reproduced two failures because the [window error presentation](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx) had lost its focusable group. It now wraps long identifiers, names the group with the localized heading and lets the keyboard scroll to the last line.

## Evidence

- [Combined Chromium probe](surface-stack-browser.cjs) used the [layout cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/surface-stack.json), production controls and styling, an encoded rig fixture and Playwright. Three initial sizes, two pointer modes and device scale factors 1 and 1.5 produced 12 runs and 24 geometry readings including resizes. Each reading had zero gap, one divider at the sampled intersection, 12 px of reserved bottom space and zero horizontal overflow. The minimum visible control area measured 64 px. The final compass button, playback toggle, fold, cancellation, fault focus and toolbar removal succeeded.
- [Active terrain](world-status-browser.cjs), [idle terrain](terrain-hud-browser.cjs) and [playback shortcuts](rig-browser.cjs) each passed six layouts. The standalone playback probe substitutes leaf controls. The combined probe renders the actual controls.
- [Window error probe](window-error-browser.cjs) reached the end of both messages. The 156 px and 214 px panes scrolled 288 px and 186 px respectively with no horizontal overflow.
- [React UI](react-suite.cjs) passed 2,987 tests in 187 files. [Renderer](vitest-editor-targets.config.ts) passed 982 tests in 48 files. [3D](vitest-world-status.config.ts) passed 102 tests in 12 files. Focused runs passed 90 border checks and 44 window tests. Counts overlap. [TypeScript](world-status-types.cjs) reported no errors in 21 selected files.

## Remaining verification

These are DOM checks, including emulated touch. They do not prove physical touch, GPU output or platform-native layout. The test tools still report multiple Three.js instances, React act warnings and mocked scene elements in DOM tests.

The headless native routing run ended with E0433 in Store text I/O. Both the current manifest and lockfile already listed the required replication crate when inspected. The retry is queued. The combined mounted shortcut, table, ink and presentation job is compiling. Layout laws, framework tests and linked navigation also await capacity. The [earlier findings](terrain-presentation.md) and [Pack companion issue](review-window-ownership.md) remain part of the repository-wide work.
