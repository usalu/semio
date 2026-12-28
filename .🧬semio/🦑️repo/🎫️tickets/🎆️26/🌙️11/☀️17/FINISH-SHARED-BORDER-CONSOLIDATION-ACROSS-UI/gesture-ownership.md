# Keyboard and touch gesture ownership

## Scope and evidence

The [shared cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/owners.json) use two shells with the same plan and world identifiers. The first run incorrectly reported a cycle target on the left plan from the right plan. The [gesture probes](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts) now use shell identity before window identity. The shell checks input ownership before reserving Escape. A pending Space release belongs to the original mounted window and kind. It is consumed once and cancelled on pointer activity, hidden document, blur or owner change. Keyboard gestures retain the matched binding's own arguments.

The [touch toolbar](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎛️gesture-bar/🟦️.tsx) previously displayed two command sets in the untouched shell. Its listeners now follow the drawing surface. A shell supplies its own command source, and selection additions are local to the window and cleared when the bar leaves. Remounting a window requires a new touch. The [shell dispatcher](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx) uses the same mounted windows and shortcut overrides for keyboard and touch. [Enter cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎛️gesture-bar/🧪️tests/🧫️fixtures/🗝️commands.json) include a binding declared by another editor and a secondary Enter chord. Both failed before the change.

The toolbar now uses the shared wrapping row and meets the frame clearance directly. Its contents scroll when the available height runs out. The [Chromium test](gesture-bar-browser.cjs) mounted two roots, used the same window name in both and activated the last command by touch. It exercised the actual toolbar with injected commands. It did not load a full app or use a physical touchscreen.

| Language | Width in pixels | Rows | Vertical scrolling | Horizontal overflow |
| --- | ---: | ---: | --- | ---: |
| German | 176 | 4 | yes | 0 |
| German | 320 | 2 | no | 0 |
| English | 620 | 1 | no | 0 |

## Verification

- [Bun and SQLite](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/⌨️gesture-keys/🟦️.test.ts) passed 40 tests with 113 assertions.
- [React and jsdom](vitest-gesture-ownership.config.ts) passed 46 tests in five files. The 2D host tests send a touch to an unrelated target before the canvas. The activation checks await the mounted target. The runner reports multiple Three.js instances.
- [TypeScript](gesture-ownership-types.cjs) reported no errors in 16 selected sources in a 4,008-file program. The shell transfer reference now describes the boolean returned by newDocument.
- The wider renderer suite passed 984 tests across 48 files. Counts may overlap.
- Native checks are still running or queued. No native results are inferred from the browser checks.

Related work includes [keyboard routing](keyboard-window-actions.md), [surface actions](surface-action-ownership.md) and [editor chrome](editor-chrome-verification.md).
