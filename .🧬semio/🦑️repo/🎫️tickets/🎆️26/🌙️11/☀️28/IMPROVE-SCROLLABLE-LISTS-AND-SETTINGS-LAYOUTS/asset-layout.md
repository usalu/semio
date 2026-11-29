# Staffage asset browsing

The all-assets page and phone categories give the result list a focusable, named scroll region. Search, sorting, and filters share a wrapping row above it. Expanding filters scrolls the controls within 55% of the pane so readers can still reach results. Navigating back from a phone asset restores the list position. The desktop category grid retains its existing scroll surface.

The grid-scroll and shared-border suites passed all 25 tests. The phone regression failed before implementation. The Chromium check ran the actual site with its catalog and verified that scrolling to the last result left the toolbar and document stationary, with no horizontal overflow. Opening the filters also kept both the full controls and the results reachable.

| Viewport | View | Results height | Content height | Results height with expanded filters |
| --- | --- | ---: | ---: | ---: |
| 390 × 800 | Phone category | 495 | 3,704 | 311 |
| 844 × 390 | Touch landscape category | 150 | 3,704 | 145 |
| 900 × 500 | Tablet category grid | 258 | 4,750 | 201 |
| 1,280 × 720 | All-assets desktop grid | 487 | 21,629 | 301 |

The ticket’s check-assets.cjs accepts the local Staffage server URL as its argument and runs these checks with Playwright and installed Chrome.
