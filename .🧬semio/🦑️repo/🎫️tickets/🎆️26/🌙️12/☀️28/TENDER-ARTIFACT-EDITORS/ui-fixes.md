# UI audit 2: fixes

All findings were reproduced on a fresh build (`node build.mjs <scratch>`, Chrome, served from a local static server) before they were changed.

## Verification

- `node test.mjs <scratch>` in `✏️s/🔌️plugins/📑️tender` exits 0: `tsc --strict`, 851 node tests, the dev contract tests, build and the browser suite (Chromium).
- New: `🧪️tests/ui-fixes.mjs` + `.json` (called from `browser.mjs`): en-GB, de-CH, de-DE, de-AT at 1440/768/375 px, light and dark, axe WCAG 2.1 AA, overflow and truncation checks. `SHOTS=<dir>` writes screenshots; they were reviewed and then deleted.
- New node tests: `locale.test.ts` (checked against ICU `Intl`), `undo-history.test.ts` (checked against `immer` patches).
- `subedit.mjs` now also leaves through browser Back, so the unsaved-change guard is covered.

## Findings

| Finding | State | Change |
| --- | --- | --- |
| H1 | fixed | Menu button up to 1100 px, modal drawer with focus trap, Escape, backdrop (`drawer.ts`) |
| M1 | fixed | Dialogs and tabs are history entries; Back closes the top dialog through its normal close path (`navigation.ts`) |
| M2, M3, L4, L7 | fixed | `formats/locale.ts` for grid, dialogs, preview, PDF, Layout, order publications; focused cells show the plain value |
| M4 | fixed | Invalid value stays in the cell with an inline message, also after reload (`bill-cells.ts`) |
| M5 | fixed | Deduction note on the row and in the position dialog; "Negative value" is listed in the export review |
| M6 | fixed | Empty state with add section, add position, import |
| M7 | fixed | Bilingual lead and next step; technical text behind details (open for domain errors, closed for parser errors) |
| M8 | fixed | "New project" is the primary action; keeping the original is on by default and says it stays on this device |
| M9 | fixed | Undo and redo are rebuilt from stored events (`undo-history.ts`, `Journal.stacks`) |
| M10 | fixed | Omitted prices and VAT are described and not counted; "All fields match" is not shown beside differences |
| M11 | fixed | System, light, dark; colour roles in `theme.css`; document pages stay light |
| M12 | fixed | Titles wrap; section amount has its own line on phones |
| L1 | fixed | No empty client/reference line |
| L2 | fixed | Two outlined buttons side by side |
| L3 | fixed | The preview's PDF button downloads (request editors keep the enclosed native bill) |
| L5 | fixed | Message names quantity x unit price and the limit |
| L6 | fixed | Search, rename, duplicate, delete with confirmation (`projects.ts`) |
| L8 | fixed | "Download this version as a file (JSON)" |
| E1S warning | done | Shown for E1S (and CRBX without Semio data) with optional, alternative or note rows; button switches to CRBX |

## Behaviour to know about

- In German locales `3.125` typed into a cell now means 3125, because `.` groups thousands. `3,125` is the decimal.
- de-CH uses a decimal point and `’` grouping (CLDR). Settings now offers de-CH and de-AT besides de and en.
- Layout files written before this change carry ungrouped calculated amounts and are refused on reimport. PDF reimport is unaffected (embedded data).
- Deleting a project removes its events, originals and file sets from the browser. Saved requests and bid comparisons of that project are not removed.

## Existing tests changed

Expectations updated for grouped/padded numbers, formatted dates, checked "keep original", inline invalid cells, omitted-price readback and direct PDF download (`browser.mjs`, `grid.mjs`, `peers.mjs`, `import-selection.mjs`, `print-*`, `precise-pages*`, `order-*`, `alternative-publication.test.ts`, `paste.json`: `3,000.50` is now a valid grouped number).

- `browser.mjs` no longer pages the X83 readback differences (there are none now).
- `browser.mjs` asserted a `01.0010` commercial note that the position-types work no longer produces; it now asserts the stated-total note. The owner of that work should confirm.

## Not covered

- Firefox and WebKit, real touch devices, screen readers.
- Back with an open unsaved bid comparison; the order editor in de-CH was not looked at.
- The export comparison text file and the bid report keep ungrouped numbers.
- `repo` was not used (its MCP tools did not load), so no blocker report was filed.
