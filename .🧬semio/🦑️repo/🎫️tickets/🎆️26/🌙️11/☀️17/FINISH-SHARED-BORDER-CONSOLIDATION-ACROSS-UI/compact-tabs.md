# Compact editor panels and keyboard access

## Reproduction and behavior

At 146 × 96 pixels, six German panel tabs wrapped to four 24-pixel rows. Both the top and bottom panels lost their entire visible content area. A height limit alone left tabs above the scroll origin in the bottom panel.

I chose to reserve at most half the available height for the wrapped header, rounded down to whole header rows with a minimum of one. At 146 × 96 this leaves 48 pixels each for tabs and content. The tab strip scrolls independently. Its shared edge and the body's clearance use the same measured depth. The scroll area starts at the top even for a bottom-docked ribbon. Resizing keeps the focused tab or the deepest selected tab in view.

Four shared Tabs cases lost every keyboard entry point when the selected or focused trigger was missing or disabled. The list now preserves a valid stop, otherwise prefers the enabled selection, then the first enabled tab. Keyboard traversal ignores nested lists and does not change selection while repairing focus. A trigger that disables itself independently also has a regression test.

## Verification

- The permanent Chromium test mounts the real Panel and compiles the UI theme. It exercises two anchors, five host sizes and English and German labels. It checks the header's painted position and declared clearance, the ability to focus and hit each tab, and pointer access to the first and last of 24 body items. The smallest host height is 72 pixels. The standalone [probe](compact-tabs.cjs) was used to reproduce the clipping.
- [UI tests](vitest-compact.config.ts) passed 290 tests across 26 files including the Chromium case. Existing warnings included React act configuration in shared-border tests, duplicate Three.js modules and an unrecognized layers element.
- The [edge checks](panel-edges.cjs) passed 48 positions and eight drags. The [TypeScript check](compact-types.cjs) reported zero errors in five sources.

These results cover the shared React components in Chromium and jsdom. Other browser engines, native panels, all plugin combinations and cross-platform execution remain unverified. For the last native test limits see [native run scope](native-run-scope.md). The wider consistency goal remains open.
