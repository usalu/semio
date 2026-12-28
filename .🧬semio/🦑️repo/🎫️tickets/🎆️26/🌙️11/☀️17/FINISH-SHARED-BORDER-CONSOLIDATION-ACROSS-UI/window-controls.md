# Window controls and status layout

## Browser

The Chromium case initially placed controls outside the frame and over pane toggles at 320, 210 and 164 pixels. It also exposed partially hidden keyboard targets at 210 and 164 pixels. The controls now occupy a separate row when their measured content would leave less than the framework's minimum panel width. That row scrolls horizontally. Focus changes and resizing reveal the whole button locally. At wider sizes the controls share the header again, and the pane positions reserve only the occupied width.

The unsaved status and retry action are separate shared-border cells. The retry button no longer forms part of the live announcement. The browser test uses the real German folder failure, retry action and history indicator with Actions, Search and Window Options. It resizes from 960 down to 164 and back to 960 pixels, checks a zero-pixel seam, tabs across buttons and submits Retry once at the smallest size. The wide-mode test initially sampled the theme before React had populated the newly applicable classes. It now applies the generated styles after the resize layout settles.

## Native

Previously history and unsaved status occupied the bottom centre, with a gap between them and no clearance for Utilities or the tool line. The frame now calculates a single area for all six pane passes. Status cells occupy a top row when two control heights remain for the editor. Shallow windows use a right column if at least four control widths remain. The two cells share one divider. In a pane too small for either arrangement the renderer preserves the interactive controls and omits the per-pane status cells. The browser's scrollable retry row and the native status-only presentation are still different.

## Evidence

- The [Chromium and renderer cases](vitest-rail.config.ts) passed 46 tests across four files. The browser also reproduced four native reference layouts with CSS Grid, including a 120 by 48 pixel pane with a side column.
- The [window and navigation selection](vitest-search-navigation.config.ts) passed 115 tests across six files. The [saved state cases](vitest-save-controls.config.ts) passed six tests. The suites logged duplicate Three.js warnings.
- The [renderer check](activation-types.cjs) reported no errors across 1,257 selected sources from 8,273 files. The [Rust parser](native-search-parse.cjs) accepted 32 sources.
- The previous [standalone hardware-independent run](panel-edges.py) finished with exit code zero and 6,144 open anchors. This entry predates the status geometry cases. It does not establish linked renderer behavior.

## Remaining checks

Both isolated runs finished with exit code zero and 6,144 open anchors each. The later run also checked status geometry, page focus and floating panel controls. The [linked search test](native-navigation.md) has started compiling. The complete native UI, pointer and accessibility behavior, editor catalogue and platform matrix remain unverified. See also [utility ownership](utility-focus.md) and [embedded geometry](embedded-editor-geometry.md).
