# Centered Panel Toggles

The React panel body was centered, but its open cap and shorter tab rows started at the left edge. Top-middle and bottom-middle panels now center the cap and each tab row independently. The tab scroller still handles overflow.

Chrome with Playwright measured the Command toggle across opening and closing at both anchors with 225 px and 360 px panels. The midpoint was 600 px folded, 599.992 px open and 600 px folded again. Both edges expanded equally within the one-pixel tolerance.

All 17 footer and panel component tests passed in Vitest with jsdom. The plain repo test-file runner lacked a DOM for this suite.

## Search Panes Inside Windows

The window Search toggle moved 117.59 CSS pixels left on opening. Its pane body was already centered. The window pane now passes its horizontal anchor alignment to the shared window cap.

Playwright opened and closed Search in the actual React Window at widths of 375 and 900 CSS pixels. In both cases the toggle midpoint moved less than 0.01 CSS pixels, and the pane grew equally to both sides within one pixel. All six browser cases passed.
