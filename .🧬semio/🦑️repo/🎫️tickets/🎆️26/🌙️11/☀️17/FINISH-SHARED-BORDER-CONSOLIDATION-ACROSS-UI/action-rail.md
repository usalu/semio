# Action panels and constrained editor windows

## What changed

Both action lists now share one scroll layout. The search field remains above the scrolling rows. A minimum row height keeps the last action reachable even when the panel has very little height. Chromium previously measured the search field 744 pixels above the frame after pressing End in a 164 × 120 panel.

A catalogue now follows the same utility restrictions as a standard action form. An application can still disable individual rows. Framework actions such as Undo stay available unless the catalogue explicitly disables them. The test trace covers two programs with identically named windows, a blocking utility, a permissive utility and an explicit exclusion.

A window fault now shows the plugin's translated notice, or a known service sentence when the plugin has none. A keyboard-operated disclosure keeps the diagnostic available. Long unbroken messages wrap and the window scrolls. Operation diagnostics use the same service text and retain unknown messages. Pending imports without a preview no longer mount an empty image.

## Evidence

- The focused configuration passed 42 tests across four suites. Chromium mounted both kinds of action panel with the compiled theme at 164 × 120, 240 × 216 and 320 × 384. The checks measure the edge at three horizontal positions, search position, row overflow and final keyboard focus. They also filter, activate one action with Enter and clear with Escape. A 256-character diagnostic was expanded by keyboard in the smallest window.
- The renderer's exhaustive configuration originally discovered only one of the five selected suites. I registered editor feedback and browser document tests in the regular renderer list and both Chromium geometry suites in the exhaustive list. The filtered run then passed 25 tests across all five files, including the previous grid matrix. The full exhaustive corpus was not run.
- The wider editor run passed 899 tests in 43 files. These test counts overlap. Logs included duplicate Three.js warnings and simulated dropped host effects.
- The selected TypeScript check found two remaining errors across 1,240 sources. The generated table types still lack rowHeaders and header. The scheduler did not have capacity for the previously attempted native generation step. See [grid viewport](grid-viewport.md).

## Scope

These checks cover the web renderer. They do not prove complete coverage of every plugin, desktop shell, mobile layout, native platform or development container. The monorepo goal remains active.
