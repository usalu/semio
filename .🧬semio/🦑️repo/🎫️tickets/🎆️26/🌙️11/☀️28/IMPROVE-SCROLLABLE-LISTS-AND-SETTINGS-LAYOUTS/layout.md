# Scrollable lists and settings

Staffage keeps the catalog search and filters above a keyboard-focusable results region. Filters wrap and can scroll independently when expanded. Phone browsing restores the results position after visiting an asset. Focused collections keep their title and actions visible as cards scroll. The collection views share an asset index for card rendering and action availability.

The asset viewer uses a bounded settings rail on desktop and the page scroll on phones. Analytics controls follow the selected representation, and selecting Custom opens the scale editor. Shared tables scroll on both axes when their contents exceed the pane and apply the chosen row density. The node graph catalogue stays within its pane when opened near an edge or resized.

## Verification

| Surface | Check |
| --- | --- |
| Asset browsing | Chromium at 390 × 800, 844 × 390, 900 × 500 and 1280 × 720, including expanded filters. The toolbar stayed in place and all results were reachable. |
| Collections | In Chromium at 1024 × 600 in German, pressing End in Stadtleben moved the cards, kept the heading visible and left the document stationary. The collection and grid suites passed 21 tests. |
| Viewer settings | Chromium at 1440 × 900 in English and 320 × 640 in German. The desktop rail scrolled 617 pixels independently. All phone controls fitted the available width and the last section was keyboard reachable. |
| Staffage regressions | Seven related suites passed 58 tests covering settings, model controls, borders, language, navigation, and text reachability. The wind integration also passed. |
| Shared tables | Seven component checks passed, including both-axis overflow and all three row densities. |
| Node catalogue | Chromium exercised opening, expansion, pane resizing and keyboard selection of the final result in a 190 × 92 pane. |

The browser checks used Chromium on macOS. The requested Claude models were unavailable in this session, so coordination, implementation and review used native Codex agents.
