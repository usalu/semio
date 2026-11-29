# Playground layout verification

The playground gives the stage its own measured rectangle. On desktop it shares a row with the asset picker. On a portrait phone the picker follows the stage, before the timeline and editing controls. Scene settings are folded on arrival. The section and plan fit both available dimensions, and the 3D canvas grows with its stage.

The asset picker shows up to 24 preview rows per page, with search and paging outside the list’s own scroll region. Searching restarts on the first page. The catalog loading notice follows the workspace, keeping space for results even during loading in a shallow landscape window.

The playground tabs, drag, and shared-border suites passed 27 tests, including selecting the last asset in a 65-asset catalog. Chromium verified paging via pointer clicks, stationary search controls while scrolling, zero horizontal overflow in the picker and a 44 × 44 pixel minimum for touch paging buttons.

| Viewport | Language | Section stage height | Asset list height |
| --- | --- | ---: | ---: |
| 1280 × 720 | English | 394 | 342 |
| 1280 × 950 | English | 560 | 508 |
| 390 × 800 touch | English | 256 | 225 |
| 844 × 390 touch | German | 192 | 121 |

The 3D canvas measured 466 pixels high on the tall desktop and 151 on the portrait phone. The initial desktop stage used 160 pixels before the layout change. The check-playground.cjs script accepts a locally running Staffage URL and exercises the actual catalog.
