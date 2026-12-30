# Position grid

Plugin `✏️s/🔌️plugins/📑️tender`. Modules `grid-formula|ops|select|renumber|keys|bulk|drag|ui.ts`, `grid.css`; tests `🧪️tests/grid.test.ts`, `grid.json`, `grid.mjs` (called from `browser.mjs`).

## Behaviour
- Keys: arrows, Enter/Shift+Enter, Tab/Shift+Tab (quantity and price), F2, Escape, Ctrl/Cmd+D, Ctrl/Cmd+Enter (insert below), Alt+Up/Down, Alt+Shift+X or Delete, Shift+Space, Shift+Up/Down, Ctrl/Cmd+A, `?` (help). Text editing keys stay native while the caret is inside a value; Ctrl+Alt and Ctrl+Cmd (screen readers) are ignored. Ctrl/Cmd+Z in an unchanged cell undoes the document.
- A section heading is selected only when picked itself (or in a range / select all) and drops out when a member is cleared.
- Each bulk edit, move and renumbering is one `splice` event.
- Moves keep codes. Sections move only among siblings, so totals stay per section; positions move anywhere. No reordering while a search or type filter is active.
- Formulas: `+ - * / : × ÷ ·  x ()`, comma or point, exact fractions, rounded half away from zero to 3 decimals. A plain number is stored as typed. Prices do not take formulas.
- "Settings > Renumber" now opens the new dialog. The former flattening to one section level (`normalizeCodes`) is removed; export copies still use `renumberFor`.

## Verified (node 24, Chrome headless)
- `node --test 🧪️tests/grid.test.ts`: 12 pass. Formulas (3000 random) and percentage prices (3000 x 4 roundings) agree with decimal.js.
- `node --test 🧪️tests/*.test.ts`: 622 pass (before the last label edits).
- `grid.mjs`: desktop English 1280px, touch German 375px (incl. real touch drag), axe WCAG 2.1 A/AA clean, no horizontal overflow, no page errors.
- 10,000 rows + 100 sections, ms including test round trips: arrow 3-19, next page 23-31, check 35-96, select all 32-53, price preview 21-47, price apply 80-116, undo 56-148, move 58-122, renumber 86-135.
- Screenshots reviewed; fixed group-row wrapping, mobile checkbox/handle layout, bar label wrapping, formula hint spacing.

## Not passing / not covered
- Full `browser.mjs` does not finish: it stops after the grid and position-type scenarios at `click("delete-22")` (line ~540); the demo bill gained rows. With that bypassed in a temporary copy, further stale expectations followed (price table 16 -> 18 rows; commercial-warning text `01.0010` near line 958). The part after line 958 is unverified against the grid.
- Firefox, WebKit, real screen readers (VoiceOver/NVDA) and real touch devices not tried.
- The list keeps the existing 100-row pages (no continuous virtual scroll). Keys cross pages; pointer dragging does not (use Move to, or collapse sections).
- Mobile cells keep the decimal keypad, which has no operators: enter formulas in the position dialog or with a hardware keyboard.
- GAEB/ÖNORM export numbering (`formats/numbering.ts`) would give notes a code; not changed here (`hierarchy` is only exported now). The grid's own renumbering leaves notes unnumbered.
