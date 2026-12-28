# Keyboard focus in resizable editor panes

## Shared scrolling

The browser window controls, foldable pane bodies, shared scroll areas and scrollable layouts use a common focus calculation. It moves only an overflowing axis that accepts scrolling. It considers the viewport's borders and scroll padding and leaves the surrounding document alone. Each pane or scroll area observes size changes while focus is inside it. The existing controls observer uses the same calculation.

Sticky layout bands are outside the scrolling content's focus area. Focusing one of their controls previously moved the canvas by 48 pixels in the new test. A change to band height updates the protected area and reveals the focused content again. In the first run a footer expanding from 24 to 44 pixels obscured 20 pixels of the focused row.

## Browser evidence

- The [interactive Chromium run](editor-pane-browser.cjs) originally missed a class that appeared after the first layout pass. This made the window controls overlap Actions. The harness now rebuilds its stylesheet until the rendered classes settle. The production theme already scans component sources.
- After that correction the five-layout run exposed 16 failures when an editor shrank with focus inside Actions, Window Options or Utilities. All five layouts then passed with the shared behavior, including the zero-pixel edge checks, keyboard toggles, touch and window resizing.
- The [scroll focus test](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/🧪️tests/focus.test.ts) checks Chromium geometry against [language-neutral dimensions](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/🧪️tests/focus.json). The outer host stays at its original 30-pixel scroll offset.
- A frame test required an inline minimum height on the layout root. Current layouts place a flexible basis on the middle area or scroll port. The [replacement layout test](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/🟦️.tsx) measures a 24rem auto-sized canvas between the bands or a 24rem scroll port including both bands. Both fit a bounded 180-pixel host on desktop and mobile.

## Final browser checks

The [pane selection](vitest-editor-panes.config.ts) passed 385 tests in 36 files. The [layout selection](vitest-layout-sizes.config.ts) passed 38 tests, the [controls selection](vitest-rail.config.ts) passed 46 and the [renderer selection](vitest-editor-targets.config.ts) passed 965. These selections overlap. The [focused type check](editor-pane-types.cjs) reported zero errors across 12 selected sources. Logged warnings included duplicate Three.js imports, an unrecognized layers element in the mobile sheet test and missing refusal labels.

## Remaining checks

The [native navigation](native-navigation.md) build is being retried. The [utility lifetime](utility-lifetime.md) harness passed. Neither run establishes native keyboard scrolling. The tests above use Chromium with selected desktop and touch layouts. The remaining browser engines, native accessibility and complete editor matrix are unverified.
