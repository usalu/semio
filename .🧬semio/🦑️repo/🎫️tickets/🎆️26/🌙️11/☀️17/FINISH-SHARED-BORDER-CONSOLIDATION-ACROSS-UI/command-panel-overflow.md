# Command panel layout and navigation

The [shared fixture](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/⌨️Command/🧪️tests/🧩️component/viewport.json) drives the [Chromium checks](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/⌨️Command/🧪️tests/🧩️component/viewport.test.ts) and [component tests](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/⌨️Command/🧪️tests/🧩️component/🟦️.tsx). The panel uses a single bounded grid row. The search field and close button have separate hit areas. Only the results scroll. Grouped rows reach both edges, and touch controls use the shared minimum height.

## Reproductions

Grouped results initially had 3.1875 px insets on both sides. A 300 px list extended below a clipped dialog at small heights. Touch input and rows measured about 29 and 40 px before the 44 px minimum was applied. Disabling automatic scroll anchoring also exposed clipped selections after groups changed order.

The [command component](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/⌨️Command/🟦️.tsx) now follows the active descendant on resize and when its index changes. It uses local document order to break score ties, excludes hidden groups from navigation and handles page jumps in short looping lists. The search test models a real scroll container and accounts for its current offset.

## Verification

- 15 tests across two files passed. Playwright drove Chromium through four viewport sizes from 780 × 600 to 240 × 200 with English and German content in desktop and embedded touch contexts. Checks cover row hit testing, shared edges, resize, reorder, keyboard and pointer selection, focus and active descendant identity.
- 119 search and navigation tests in six files and 979 renderer tests in 48 files passed. TypeScript reported zero errors for six selected sources.
- Earlier related runs passed 54 mobile and UI checks, 385 pane checks and 46 editor action and feedback checks. Suites overlap. Some renderer tests emitted duplicate Three.js import warnings.

These checks cover the web component. The native action routing, linked navigation and mounted pane shortcut tests remain pending. No claim of full platform coverage is made.
