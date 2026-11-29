# Playground browser checks

Playwright exercised the German Staffage playground in desktop Chromium. The original desktop palette expanded to 3,404 px and moved the search field when scrolling through assets. At 390 × 800 the stage started 188 px below the bottom edge of the playground. At 844 × 390 it started 498 px below that edge.

The regression runner `playground-de.cjs` checks canvas visibility, independent palette scrolling, a visible scrollbar, the focus outline on the picker, usable row height, and horizontal fit. Moving to the next page of assets must start the new list at the top.

| Window | Canvas visible | Palette visible |
| --- | ---: | ---: |
| 1280 × 720 | 394 px | 342 px |
| 390 × 800 | 256 px | 225 px |
| 844 × 390 | 179 px | 121 px |

All three sizes passed. The two narrower windows used touch emulation. Each picker showed its scrollbar and focus outline. Clicking the forward and backward pager controls worked at every size. A separate landscape regression initially exposed an outer scrollbar that intercepted the pager; the final run verified the corrected pointer target.
