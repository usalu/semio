# Mobile tab overflow

The shared panel tab row now reveals a keyboard-focused tab inside its own scroll area and recalculates visibility after resize. Wrapped panels use the enclosing chip area. Moving keyboard focus back from a disappearing arrow preserves the scroll position at the edge. Arrow scrolling respects reduced motion and limits each step to the uncovered width. Mobile rows use the existing 44 CSS pixel touch minimum for both tabs and arrows. The same measurement reserves space for the fade and the focused label.

## Reproduction and checks

The language-neutral mobile-overflow.json exercises six labels in each of English and German across two nested rows. The Chromium test renders the production Layout with its generated CSS, checks both ends of each focused button with browser hit testing, and measures the seams between both rows and the content. The viewport moves through 680, 320, 224 and 390 CSS pixels. At 224 pixels it also exercises Home, ArrowRight, sequential Tab focus, repeated taps and Enter on both arrows.

Before the fixes, the selected child stayed outside the viewport after six of eight resize checks, the arrows measured 24 pixels wide, and Tab left three labels partly covered. A subsequent test caught the forward arrow returning after keyboard handoff. The final run passed with zero gap at both seams, no horizontal document overflow and no parent displacement during child navigation.

| Check | Result |
| --- | --- |
| Layout, color and panel suite including Chromium | 42 passed in 5 files |
| Panel, frame and tab checks | 385 passed in 36 files |
| Focused TypeScript diagnostics | 14 selected sources, zero errors |
| Editor and action tests | 46 passed in 4 files |
| Broader renderer suite | 965 passed in 48 files |
| Broader TypeScript diagnostics | 1,260 selected sources, zero errors |

The first three checks ran again after the keyboard handoff change. The broader runs preceded that final adjustment. Some suites reported duplicate Three.js imports. Counts are per run and may overlap.

## Remaining coverage

Chromium ran locally with touch emulation. Physical devices, other browser engines and all operating systems remain unverified. The linked navigation check is being retried after a retained-tree correction. The isolated utility and mobile tab checks passed. See [mobile panel selection](mobile-panel-selection.md) and [native navigation](native-navigation.md) for the scope of those jobs. These checks cover a subset of the repository-wide goal.
