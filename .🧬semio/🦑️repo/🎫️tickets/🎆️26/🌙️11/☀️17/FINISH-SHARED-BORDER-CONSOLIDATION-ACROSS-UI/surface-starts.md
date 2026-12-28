# Empty surfaces and failures in split panes

## Changes

[SharedBorderPrompt](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx) owns one frame around a message and its controls. The group stays within the host and scrolls vertically when needed. The [empty-state overlay](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🈳️empty-state/🟦️.tsx) used by Canvas and World now also provides the [graph prompt](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🫥️empty-hint/🟦️.tsx). The graph supplies its own translated search action. A single example opens immediately. Multiple examples form a second attached row, with the same recent-document action where available. Selection closes the picker. Escape closes it and restores focus before any shell panel dismissal. Removing the examples also resets the expanded state.

The shared alert presentation covers graph session retry and [window errors](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx). The error group can receive keyboard focus, wraps long document identifiers and keeps its localized heading.

The decoder now rejects a malformed action list or an unknown property as specified in the existing schema. Previously it silently removed invalid entries and returned the rest of the state. The touch-search oracle also specifies the numeric type inside its conditional branch.

## Evidence

- The initial 156 × 104 surface exceeded the pane. Chromium also reproduced a panel closing before the picker and a one-pixel overflow on a wide prompt. The [layout cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🈳️empty-state/🧫️fixtures/surface-layout.json) run through [Playwright](surface-layout-browser.cjs) on both graph and generic surfaces in English and German. Eight combinations passed. Both narrow layouts scroll, both 720 × 480 layouts fit, adjoining action rows have zero separation and the smallest button height is 44 CSS pixels. Escape returned focus, the second example loaded and a subsequent Escape reached the panel.
- The [window browser check](window-error-browser.cjs) rendered a real Window with a long identifier. The End key scrolled 436 pixels at 156 × 104 in English and 290 pixels at 214 × 110 in German, with no remaining vertical distance and no horizontal overflow. The browser probes use focused component bundles in Chromium and the framework theme.
- [Surface tests](vitest-surface-starts.config.ts) passed 17 checks across three files using Testing Library, Ajv, axe and accessible name computation. [Window tests](vitest-window-error.config.ts) passed 44 checks. [Selected TypeScript diagnostics](surface-starts-types.cjs) passed for 11 sources from a 2,572-file program.
- The [full UI package](react-suite.cjs) passed 2,985 tests across 187 files.
- The [broader editor configuration](vitest-editor-targets.config.ts) passed 982 tests across 48 files and the [mounted editor configuration](vitest-catalogue.config.ts) passed 219 across seven. Counts overlap. Existing Three.js multiple-instance and simulated 3D DOM casing warnings remain.

## Native verification

The original projection law passed with exit status zero in run 20261228T103902131Z-31655-d6wwiw. One other case was filtered out. Native table run 20261228T105620833Z-95206-f4qlbd stopped at six private field errors in the flex test companion. The [test fixture](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs) now funds and pushes an actual grid node and reads styles and tracks through [borrowed accessors](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📐️flex/🧮️flex-tree/🦀️.rs). The retry includes table rows and columns, grid retirement, Taffy comparisons and the cross-engine fixture. Five native jobs remained live at the last poll. Their results and cross-platform parity remain unverified.

See also [catalogue transfers and previews](catalogue-ownership.md).
