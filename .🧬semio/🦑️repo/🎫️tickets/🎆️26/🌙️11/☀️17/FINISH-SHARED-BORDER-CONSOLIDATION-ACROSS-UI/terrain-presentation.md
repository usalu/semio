# 3D status and terrain controls

## Layout

The [3D host](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx) now mounts one [status rail](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🪟️status-rail/🟦️.tsx) for mesh transfers, surface errors and computation. In a terrain view it shares the panel frame above the fold button. Folding settings keeps cancellation and retry available. In a plain viewport it accounts for the safe area on the right. A 184 px pane with 12 px reserved previously placed the left edge at −12 px. The browser now verifies both edges. Quality choices share borders between rows.

The smallest 208 × 226 touch case left 21.75 px and 32.61 px for two scrolling areas with 44 px controls. The [terrain panel](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🖥️hud/🟦️.tsx) now uses one scroll area for settings and readout at panel heights through 15 rem. That leaves 54.36 px visible with all three transfer actions present. Larger panels retain independent scrolling and keep the compass below settings. The map controls align to the right edge.

## Ownership

The [portable cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/status-rail.json) and [browser and component tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🪟️status-rail/🟦️.tsx) cover two editors, four local operations, eight event types, safe area clearance, language and minimum target sizes. Six events reached a drawing surface before the [shared input handlers](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️surface-controls/🟦️.ts) were applied. Status, terrain, playback and quality controls now carry the same marker for focus handling. Pressing Cancel keeps focus on its button and still dispatches the current job identity. The editor supplies its locale to terrain labels, playback and feedback. English and German contours in the same document display 124.5 m and 124,5 m respectively. A missing locale does not select the document language.

A concurrent change reintroduced raw controller identifiers on the host. The mounted transform test caught the regression. Both transform and catalogue previews again use the owning shell’s channel. See [catalogue ownership](catalogue-ownership.md).

## Verification

- [Focused suite](vitest-world-status.config.ts) passed 101 tests in 12 files. The [renderer suite](vitest-editor-targets.config.ts) passed 982 tests in 48 files. Counts overlap. The [TypeScript check](world-status-types.cjs) reported zero diagnostics in 17 selected sources. It does not check every imported file.
- [Active transfers](world-status-browser.cjs) and [idle terrain](terrain-hud-browser.cjs) each passed six Chromium layouts with production styling. Each seam had one divider. Compass buttons touched and had a 44 px minimum dimension. The last compass button worked before transfers cleared. Cancellation, resume and retry emptied the rail. Reopening kept 157.5 m. The [playback probe](rig-browser.cjs) passed six layouts with simplified leaf controls.
- The [rig fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧫️fixtures/🎞️rig.json) now includes the sampled values, step scale, loop and fault cases exercised by the existing tests. The [pose test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧪️tests/🦴️pose/🟦️.test.ts) resolves local examples from the module directory and compares motion with Three.js. The inline surface test checks the material class before reading its texture fields.
- Chromium used emulated touch. These checks isolate the controls from GPU drawing. Mock scene elements still produce React warnings in DOM tests. Simultaneous playback and terrain in the same pane, physical devices and native rendering have not been verified by these probes.

## Outstanding native verification

Headless routing was compiling. Linked navigation, mounted pane shortcuts, layout laws and the framework checks were awaiting capacity. The Pack companion crate issue is documented in [window ownership](review-window-ownership.md). The repository-wide goal remains open.
