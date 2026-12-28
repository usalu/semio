# 👀️ Draw page seen by a newcomer (2026-12-24)

Walked in a private trial (old draw wasm, the labels agent's current TypeScript) in EN and DE, light and dark, at 1600, 1024, 605 and 375 px: start, menus, tool choice, drawing, inspector, layers, export, empty drawing, keyboard. Contrast and target sizes were measured in the page (WCAG 2.2: 4.5:1 for small text, 24 × 24 px targets). Numbers: `🗑️generated/newcomer/measures-{light,dark}.json`; pictures: `🗑️generated/newcomer/<theme>-<lang>-<width>-<state>.png`.

Limits: parts of the trial's shell are older than the source tree, so one finding of the old build (a stale "Opening example …" notice over the menu bar) is left out: the source no longer raises it (not verified in a page). The layers panel trap of the old wasm is known and not listed. Text painted inside the canvas was looked at, not measured.

State: **fixed** = in the live tree and checked in the trial before the copy; **waits** = needs an answer; **Rust** = guest side.

| # | Place | What a newcomer meets | Proposal | Side | Effort | State |
|---|---|---|---|---|---|---|
| 1 | Top bar with a left panel open, all widths ≥ 800 | The Artifact / Catalogue panel covers File, Edit, View … | The open panel starts where the menu bar ends | TypeScript | small | fixed |
| 2 | Footer with the command panel open, 1024 | "No one else is here" hidden, clicks beside "Command" go to the panel | Only the "Command" chip lies in the footer; the other tab rows sit inside the panel | TypeScript | small | fixed |
| 3 | All panels, footer, floating chips | Grey text on grey: 3.7–4.2 : 1 (light) on panel labels, tool names, menu items, tabs, footer; over 200 strings below 4.5 : 1 | Darken the muted ink (`element`) of the theme until 4.5 : 1 on the darkest panel surface | TypeScript (theme tokens) | large (design decision, regenerates tokens) | done, not yet seen on a page |
| 4 | Keyboard, every bar | Focus is a 1 px line in the frame colour: 23 of 26 tab stops show no outline | The shared-border system turns the native ring off on purpose ("focus is a stroke of the overlay") and draws it 1 px in the accent colour. Proposal: that stroke 2 px in the text colour | TypeScript (design contract of the shared borders) | small change, contract decision | done, not yet seen on a page |
| 5 | Reload | After drawing on "Blank Drawing", a reload opens the Demo example; the work seems lost. Twice (1600, 1024) a reload after a longer session was not ready after 120 s; a short session reloads in 1 s | Reopen the last drawing; find the slow reload | TypeScript (shell) | large | waits |
| 6 | Footer, command tabs | Insider words: "local only", tabs "Artifact" and "Transfer" | "only on this device", "Open with", "Import and export" | TypeScript | small | fixed |
| 7 | Export form, inspector | Every check box takes a line of its own under its label; the form looks broken and long | A toggle stays beside its label | TypeScript (CSS) | small | fixed |
| 8 | Layers list, selected row | "normal" in grey on red: 2.6 : 1 (light), 1.2 : 1 (dark) | Secondary text takes the row's ink when selected | TypeScript (CSS) | small | fixed |
| 9 | Start | No tool is visible: tools hide behind "Utilities" in the bottom left corner; an empty drawing says nothing about what to do | Tool bar open on first start; one line on an empty artboard ("Pick a tool, then drag on the page") | TypeScript + Rust | large | done except the ungrouping of the draw tools (Rust, wave 2); not yet seen on a page |
| 10 | Menus | The opened menu lies over the menu bar (its own title row on top of "Edit", "View"); every entry has the same ⊙ icon and a number | Open below the bar; real icons or none | TypeScript | large | done, not yet seen on a page |
| 11 | Footer, export | "Remote: detached", "Execute", "Tasks", "Display", "Utilities", "Open Hub and Spaces" | "Server: not connected", "Export" (or "Run"), "Running work", "Panels", "Tools", "Work together" (words shared with the wgpu shell and test fixtures) | TypeScript + Rust fixtures | small each | done, not yet seen on a page: "Not connected" with a hub; without a hub no remote or presence words (the detached tab reads "File or folder"). Native shell: list `shell-detached-words` |
| 12 | Narrow (< 768) | No way to open another drawing: the example picker is gone, "File" offers no "new" | Put the picker into the menu sheet | TypeScript | large | already reachable in the source: Menu → File → Drawings…, New drawing, Open file… (browser storage builds); rename and delete are in that panel. To confirm on a page |
| 13 | Click targets | "Keep Tool Active" 10 × 10, document colours 20 × 20, notice "Close" 34 × 19, canvas tab 58 × 16, "Execute"/"Reset" 22 high | 24 × 24 at least | TypeScript (CSS) | small | done, not yet seen on a page |
| 14 | Open menu button (dark) | White on red 3.2 : 1 | Darker red or dark ink on it (token) | TypeScript (tokens) | with item 3 | waits |
| 15 | Canvas, dark theme | "200 × 200" below the artboard is nearly invisible (dark ink on dark) | Paint the size label in the theme's text colour | Rust (scene) | small | Rust |
| 16 | Inspector | Raw floats ("31,209362808842652") | At most three decimals, full value on focus (already with ab7333e017bc355d1) | Rust | small | Rust |
| 17 | German view (old wasm) | "Drawing", "Combine", "Boolean", "Catalogue", "ARTIFACT" (already with ab7333e017bc355d1) | German names | Rust | small | Rust |
| 18 | Inspector, export form | Every row carries the same document icon: noise, and it costs label width | No default icon on value rows | TypeScript | small | done, not yet seen on a page |
| 19 | Narrow panel sheet | Tab rows scroll sideways with words cut at both edges and no hint | Fade or arrows at the edges | TypeScript | large | done, not yet seen on a page: the row fades at a cut edge and an arrow button (keyboard reachable, EN/DE names) scrolls it |
| 20 | Boot | A blank skeleton without words or progress until the editor is ready | "Draw is loading …" with a progress line | TypeScript | large | done, not yet seen on a page: the boot panel of the static site keeps saying "Draw is loading…" until the program is there |
| 21 | 375 px | Title "semio · drawing" cut; export section header cut to "ZEICHNUNG EXPO…" beside Execute/Reset | Hide the product word; put the two actions below the title | TypeScript | small | done, not yet seen on a page: phone title shows the last word only; header actions show icons only up to 420 px |

## Planned, not built

`Panel` does not yet size itself to its widest row (`panelWidthStyleV1`). `🖼️Panel/🧪️tests/📐️panel-fold` (1 of 3 cases) and `🧩️component/content-width.tsx` describe that planned state and say so in their docstring; they stay as they are until it is wired after the release, with a browser at hand.

## Pictures

| Item | Picture in `🗑️generated/newcomer/` |
|---|---|
| 1 | `light-en-1600-layers.png` (before) |
| 2 | `foot-de-1024.png` |
| 3, 9 | `light-en-1600-tool.png`, `light-en-1600-start.png` |
| 4 | done, not yet seen on a page |
| 6, 7 | before `light-en-1600-export.png`, `light-de-375-export.png`; after `after-export-de-dark.png` |
| 8 | `dark-en-1600-layers.png` |
| 10 | done, not yet seen on a page |
| 12 | `light-en-375-sheet.png` |
| 15 | `dark-en-375-start.png` |
| 20 | done, not yet seen on a page: the boot panel of the static site keeps saying "Draw is loading…" until the program is there |
