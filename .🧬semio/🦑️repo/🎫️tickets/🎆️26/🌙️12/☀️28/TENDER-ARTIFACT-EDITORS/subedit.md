# GAEB subdescription editor

[Formats](<../../../../../../../✏️s/🔌️plugins/📑️tender/formats/gaeb-subedit.ts>), [UI](<../../../../../../../✏️s/🔌️plugins/📑️tender/subedit.ts>), worker jobs `subRows` and `reviseSub`. The editor opens from the import review of a GAEB X80–X83 file with subdescriptions, and from History for retained `.x80`–`.x83` originals.

## Verified

- `node --test` over all plugin tests in `🧪️tests` and `formats/tests`: 769 of 769, including [gaeb-subedit.test.mjs](<../../../../../../../✏️s/🔌️plugins/📑️tender/formats/tests/gaeb-subedit.test.mjs>) (fast-xml-parser as the independent reader).
- [verify-subedit.mjs](verify-subedit.mjs) then [verify-subedit.py](verify-subedit.py), run from the repository root: publisher XSD 2026-09 for X80–X83 and complete-tree comparison with ElementTree. The script needed one fix: it passed `omitPricing` for X83, which the writer only accepts for X80 and X81.
- [subedit.mjs](<../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/subedit.mjs>) in Chrome at 375 px, extended to run in en-GB and de-DE, with axe WCAG 2.1 AA.
- The discard confirmation is covered in `subedit.mjs` in both locales: Back, Close, Escape, cancel by button and by Escape, discard, unload guard, and no prompt after a download.
- One-off scripts (not kept) in both locales: History entry, locked rich text, localized error for `1,5`, back, review, no horizontal overflow, and cancel and discard of the bid comparison dialog, which now shares its code with this one.

## Open in the shared tree

- The full `browser.mjs` run exited 0 before the discard confirmation was added. Later runs stop in areas other agents are changing: an ambiguous `dialog output` selector (`grid-bulk.ts`), `grid.mjs`, `position-types.mjs` and row counts. The full suite has therefore not passed with the final code.
- `tsc` over `app.ts` was clean after the confirmation was added. The last run reports errors from GAEB 90 / GAEB 2000 work in progress in `app.ts` and `formats/units.ts`.

## Behaviour to know

- Only existing elements are edited. Subdescriptions and fields are not added or removed.
- Locked: rich or styled text, markup inside numbers, any field in a signed file, prices with components, breakdown or specification flags, totals, discount or VAT, and any price in X83.
- Back, Close, Escape and page unload warn while edits are neither downloaded nor accepted into a project. This also covers the review of a revision that was not downloaded.

## Not covered

- X84–X87, subdescriptions inside PDF or ZIP packages, and History originals named `.xml` or `.gaeb`.
- Firefox and WebKit. No Playwright binary for either is installed on this machine.
- The editor parses the whole file at once and shows an indeterminate progress bar. Closing the dialog cancels it.
