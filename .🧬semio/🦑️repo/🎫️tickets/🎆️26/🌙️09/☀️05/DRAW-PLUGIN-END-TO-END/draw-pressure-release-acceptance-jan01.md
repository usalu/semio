# Draw pressure and stroke release acceptance

The existing exact-release `brushPressure` journey now sends low and high pen pressure through Chromium’s browser-level input. It checks one undo and redo for each stroke, measures the two rendered profiles, saves the drawing, and compares the complete authored layers after reload. The stroke-loss observer captures even short-lived notices. After the save barrier completes and before reload, Playwright advances the full watchdog interval and the journey checks that no loss notice appeared. The existing pinned production acceptance runner already includes this journey.

Independent browser checks confirmed that Chromium emits trusted pen events with the requested pressure and one release. Separate browser cases confirmed that the notice observer detects a delayed notice removed in the same JavaScript turn while ignoring an unrelated notice. The browser-level input follows the Chromium DevTools protocol for pen pressure. [Protocol definition](https://github.com/ChromeDevTools/devtools-protocol/blob/master/pdl/domains/Input.pdl#L1121)

| Check | Result | Managed run |
| --- | --- | --- |
| Focused pressure profile, save comparison, browser notice and trusted pen tests | 6 passed | `20270101T120137119Z-35387-og3xnx` |
| Browser journey syntax | Passed | `20270101T120137174Z-35386-bzy32y` |
| Whitespace check | Passed | `20270101T120137161Z-35383-2zb2wj` |
| Release chain status | Native producer in memory admission; previous Pages preview still installed | `20270101T120137184Z-35385-fihaj3` |

The trusted-input and watchdog checks used controlled Chromium pages. The whole undo, redo, save and reload journey requires the fresh production candidate, which the managed chain has yet to produce.
