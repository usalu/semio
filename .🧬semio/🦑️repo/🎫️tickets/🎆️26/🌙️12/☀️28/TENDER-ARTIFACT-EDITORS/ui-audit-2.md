# UI audit 2: Tender artifact editors (read-only)

Scope: static web app at http://127.0.0.1:4791/ (GAEB, ÖNORM, SIA, semio Tendering). No source file was edited.
Scripts and screenshots: `🗑️generated/ui-audit/` (`shots/`, `downloads/`, `s*.mjs`).
Viewports: 1440, 1024, 768, 375 px. Locales: en-GB, de-CH. Light and dark (`colorScheme`).

Only findings reproduced at least twice are listed. Screenshot names refer to `🗑️generated/ui-audit/shots/<name>.png`.

## Caveats

- The served source changed during the audit. `.ts` files in the tender plugin were modified at 19:26 by other workers. The demo project went from 16 to 18 positions and an "Optional and alternative work" footer appeared. Those changes are not reported as findings. Items that the build changed (for example the 375 px toolbar, which now fits) were dropped.
- PDF pages were checked with the app's own PDF viewer. `pdftoppm` is not installed, so the Read tool cannot render PDFs.
- The `repo` MCP tools did not load in this session, so no blocker report was filed.
- No page errors or console errors occurred in any run.

## Findings

### High

**H1. Sidebar with sections, project and navigation disappears at 1024, 768 and 375 px, with no menu toggle**
- Steps: open the app at 1024 px (or 768 or 375), light or dark.
- Expected: sections, Share, Projects and History remain reachable, for example through a drawer or menu button.
- Actual: `aside` computes to `display: none` at ≤1024 px. No hamburger or menu button exists. Section navigation is lost. Only the Settings dialog reaches Projects and History.
- Screenshots: `s11-1024-dark-main`, `s11-768-light-main`, `s11-375-light-main`.

### Medium

**M1. Browser back button leaves the app while a project is open**
- Steps: open the app, open Settings (or switch to the Source tab), press browser back.
- Expected: back closes the dialog or returns to the previous tab.
- Actual: the browser goes to `about:blank`. Tabs and dialogs push no history entries.
- Reproduced in two runs (Source tab, Settings dialog).

**M2. Numbers are formatted inconsistently in the bill table**
- Steps: open the demo project at 1440 px, en-GB or de-CH.
- Expected: unit prices use the same format as amounts (`4,800.00` in en-GB, `4.800,00` in de-CH).
- Actual: unit price shows `4800`, `24.5`, `0.333333333` (nine decimals) and `-4800`, next to amounts `4,800.00`. German shows `4800` beside `4.800,00`. The "Current value · 4800" line in the draft modal (M3) is also unformatted.
- Screenshots: `p1-first-impression-en-1440-light`, `s9a-default-de-ch`, `s4-03-positions-with-numbers`.

**M3. Preview and PDF print unformatted quantities and prices**
- Steps: open Preview (en-GB or de-CH). Open the PDF via the export dialog and "View PDF pages".
- Expected: quantities and prices use the same number format as amounts, with no stray unit suffix.
- Actual: Preview shows `1 PA × 4800`, `86 m × 24.5`, `3650 kg × 2,45`. The PDF shows `16403.00`, `4800.00` and `1 PA × 4800 CHF`. Amounts on screen are `16,403.00`.
- Screenshots: `s6-tab-preview`, `s9a-default-de-ch`, `s16b-pdf-viewer`.

**M4. An invalid price opens a "Review unsaved change" modal that shows no draft value and offers no way to correct it**
- Steps: in the demo project, click a Unit price cell, clear it (or type 99999999999999999999), press Tab.
- Expected: an inline message with the entered value and a correction path.
- Actual: a modal opens. It reads "Unit price · Draft #1 ·" with no value after the dot, "Current value · 4800" (unformatted), "Closing keeps this draft in this tab's history." and "Discard draft". The red error ("Invalid number" or "Amount out of range") appears at the bottom. The only actions are Discard and Close.
- Reproduced for an empty value and for an out-of-range value.
- Screenshots: `s5b-empty-price-dialog`, `s5b-huge-price-dialog`.

**M5. Negative quantities and prices are accepted silently**
- Steps: set Quantity to `-3` on 01.002, or add a position with quantity `-12` and price `-4800`.
- Expected: a warning, or rejection, for a negative quantity or price in a tender.
- Actual: `-3` stays and the row shows `-73.50`. `-12 × -4800` is saved as a positive `57,600.00` charge, with no warning.
- Reproduced twice.
- Screenshot: `s4-03-positions-with-numbers`.

**M6. Empty project says "No matching positions" with no call to action**
- Steps: create a new project with a title only.
- Expected: an empty state such as "No positions yet", with a button to add a section or position.
- Actual: the table shows "No matching positions", which implies a filter is active.
- Reproduced twice.
- Screenshot: `s3-01-empty-project`.

**M7. Import errors show raw parser messages**
- Steps: import `wrong/plain.txt` (plain text), `wrong/empty.x82` (0 bytes) and `wrong/renamed.x82` (a PDF renamed to .x82).
- Expected: plain wording such as "This file is not a GAEB, ÖNORM or SIA exchange file", with a next step.
- Actual: "Unexpected token 'h', "hello this"... is not valid JSON", "Malformed XML file · 1:0: document must contain a root element.", "XML · Invalid byte sequence for utf-8".
- Reproduced twice.
- Screenshot: `s8-import-plain.txt`.

**M8. "Replace current" is the red default in the import dialog, and "Keep the original in History" is unchecked**
- Steps: import any GAEB or ÖNORM sample while a project is open. Click "Replace current". Reload. Open Projects.
- Expected: either the original is listed as a separate project, or the default keeps it, and the wording makes that clear.
- Actual: the original is not in Projects. It appears only as "#1 · … Lakeside Pavilion" in History, even though the checkbox is unchecked. The checkbox meaning is unclear.
- Reproduced twice.
- Screenshot: `s8-import-gaeb-nested.x82`.

**M9. Undo does not survive a reload**
- Steps: edit a unit price, reload, check Undo.
- Expected: undo still available, or the design makes it clear that undo is per session.
- Actual: the edit persists, but Undo is disabled after reload with no explanation.
- Reproduced twice (output of `s13-persist.mjs` and `s13b.mjs`). No screenshot.

**M10. Export reopen check labels intentional omissions as differences, and contradicts itself**
- Steps: open Export. Choose X83 (unpriced invitation), expand "Reopened in Tender". Choose SIA CRBX and expand the same panel.
- Expected: X83 reports that prices are omitted by design, not as 17 differences. SIA does not show "All fields match" beside "143 differences" without explanation.
- Actual: X83 shows "17 differences" with rows like "Current · 4800 / File · 0". SIA shows "Reopened in Tender · All fields match" and, separately, "Standard records only · 143 differences".
- Reproduced twice.
- Screenshots: `s7b-reopen-x83`, `s7b-reopen-sia`.

**M11. No dark mode**
- Steps: emulate `colorScheme: dark` at 1440 or 1024.
- Expected: a dark theme, or at least a theme setting.
- Actual: the page stays light. No `prefers-color-scheme` rule exists in the stylesheets. The Settings dialog has language and row density only.
- Reproduced twice (screenshots and DOM check).
- Screenshot: `s11-1024-dark-main`.

**M12. At 768 px, position names are cut to a few characters, and at 375 px section rows cut the title and amount**
- Steps: open the demo project at 768 px (en-GB or de-CH). Open it at 375 px.
- Expected: names wrap, or the amount stays visible in full.
- Actual: at 768 px every position name is cut with an ellipsis at about 97 px. At 375 px the section row shows "Site prepa…" and "16,403.…" (German "16.403,…"). The section title and amount collide with the row actions.
- Reproduced in both languages and both widths.
- Screenshots: `s22-en-GB-375`, `s22-de-CH-375`, `s22-de-CH-768`.

### Low

**L1. Stray "/" above the project title when client and reference are empty**
- Steps: create a new project with only a title.
- Actual: a lone "/" sits above the title. It appears in every new project.
- Screenshots: `s3-01-empty-project`, `s20-unbroken-title`.

**L2. Export dialog: "Original files and portable copies" is an unframed undo-arrow row among bordered buttons**
- Actual: the row uses a return-arrow icon and no border, next to "Project files and ZIP", which has a folder icon and border.
- Screenshots: `s15b-pdf-click`, `s7b-reopen-sia`.

**L3. The PDF button on Preview opens the export dialog rather than downloading**
- Actual: the button opens "Export document" with PDF · A4 preselected. A user expecting a file has to press Download again.
- Reproduced three times.
- Screenshot: `s15b-pdf-click`.

**L4. Date formats differ across the app**
- Actual: header `2026-12-28`, Projects and History `28/12/2026` in en-GB, and `28.12.2026` in de-CH.
- Screenshots: `s10-de-CH` dump (`i18n-de-CH.txt`, `i18n-en-GB.txt`).

**L5. "Amount out of range" gives no limit and does not name the field**
- Steps: add a position with quantity `9999999999` and unit price `123456789.99`.
- Actual: the amount line shows "—" and the red text "Amount out of range" appears at the bottom of the dialog. The message does not say the limit or which value is too large.
- Reproduced twice.
- Screenshot: `s21-huge-with-title`.

**L6. Projects dialog has no delete or rename for local projects**
- Actual: each row is a button to open the project. No delete or rename action exists, so test projects accumulate.
- Reproduced twice (`s15-projects-list`, `s21`).

**L7. German number format is the German one, not the Swiss one**
- Actual: de-CH shows `16.403,00 CHF`. Swiss tenders normally use an apostrophe for thousands (`16’403.00`).
- Needs confirmation from the domain owner before it is treated as a defect.

**L8. Share dialog label "#1 · JSON" has no meaning**
- Actual: the button reads "Export current revision #1 · JSON" (en-GB) and "Aktuellen Stand exportieren #1 · JSON" (de-CH).

## Not reported

- Known items excluded by the brief: bulk selection, reordering, arrow-key navigation, formulas, renumbering, optional, alternative and note positions, GAEB 90 and 2000, subdescription editing.
- Duplicate codes are blocked with "Code already used". Correct.
- Source editor: invalid JSON shows the line and column and keeps the draft. Correct.
- Imports of the plugin samples (GAEB X82 basic and nested, SIA E1S, ÖNORM ONLV basic and nested, X83 media, ÖNORM media, PDF with embedded files) all open a preview. `gaeb-basic.x82` renamed to `.onlv` is detected correctly.
- Refusal messages for `source-terms.x84` ("Mixed GAEB VAT requires standard priced positions · GAEB priced subdescription 01.01.01") and `source-terms.onlv` ("Invalid ÖNORM bid VAT allocations …") are technical. Seen once, so not listed.
- Keyboard shortcut help shows Mac symbols (⌘, ⌥). Not verified on Windows or Linux.
- Bids tab: native "Choose Files" control seen once. Not reproduced on the later build.
- Export downloads for all 14 formats were saved to `downloads/`. The X80, X81 and X82 files differ in their DP phase values (80, 81, 82). Correct.
- Persistence: a unit-price edit survives reload. German language choice survives reload.
- Undo restores a replaced project within the session.
