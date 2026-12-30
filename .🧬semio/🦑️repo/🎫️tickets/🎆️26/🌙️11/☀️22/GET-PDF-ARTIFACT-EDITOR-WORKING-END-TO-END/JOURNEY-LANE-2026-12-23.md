# 🧭️ Journey lane: browser verification of the PDF 1.7 editor (2026-12-23)

`T` = this ticket folder. Runs studied: `🗑️generated/served-journey` (20:05) and `🗑️generated/journey-fixed` (20:20), both before the 21:10 landing.

## Evidence: what the saved files contain

Every PDF both runs saved was re-read with PyMuPDF 1.26.7 (first page text, rotation, drawings, title). All hold what the journeys did to them, except the two thumbnail files, which show that the keyboard move never ran:

| File (en and de alike) | Read back |
| --- | --- |
| `*-edited.pdf` (served) | 1 page, `Hello World` / `Hello Welt`, the edited title |
| `*-open-edited.pdf` | 2 pages, `Edited en` / `Edited de` on page 1, the edited title |
| `*-ops.pdf` | 2 pages, page 2 rotated 90, red rectangle and text |
| `*-thumbnail-keyboard.pdf` | marker still on page 1: no move |
| `*-thumbnail-drag.pdf` | marker on page 2: the drag swapped the pages |

## Failing checks of the last runs

| Check | Result of the last run | Evidence | Cause | Fix |
| --- | --- | --- | --- | --- |
| New document (en, de), text shown and reopen | FAIL (served) | saved files hold the text; `en-2b-inserted.png` shows it on the canvas; `textShown` false | **check**: `text()` switched to the Text layer tab, read the content the tab still held, and switched back within 250 ms | kit `shows()` keeps the tab open and polls; the check also reads the file with both readers |
| New document (en, de), save | FAIL (journey-fixed only) | `file-save-failed natural-file.archive-owner-retired` after `document archive load made no progress ... replacement owner never answered`; canvas unchanged | **product**, not explained: a folder read-back replaced the new document and stalled | open; rerun on the landed build, then host or compile lane |
| Console errors (served) | FAIL | `DEBUGREFUSE graft Info / Pages`, `reference actual= quoted=` | **product**: temporary `eprintln!` traces in `✏️editor/💾️native-save/🧱️program.rs` (lines 108, 249, 251, 288, 365, 376) | owner of `✏️editor` (features lane) removes them; they also show the appended route refusing page and info grafts |
| Incremental edit (de, journey-fixed) | FAIL | file correct and incremental; `de-open-2-edited.png` shows a blank page after 20 s, `de-open-4-reopened.png` shows the text | **check** for `textShown` (above); the blank canvas may be a **product** repaint fault | check now also requires the canvas to change; rerun decides |
| Incremental edit and reopen (en, de, served) | FAIL | as above | **check** | `shows()` |
| Details (en, de) | FAIL | click timeout: the dock tab bar covers the point (8, 8) of the window body | **check**: clicked a panel position | click removed; the title is now read from the saved file and the Text layer |
| Page strip: collapsed, ArrowRight exposes move rows | FAIL | rows are `[expanded]`; no move rows | **check**: rows are open by default and offer move rows only for the selected page (`🔭️view/🖼️thumbnails`) | select with Enter, then expect the named child rows |
| Page strip: keyboard move | FAIL | focus went to row 2; saved file unchanged | **check**, same wrong model | Enter, ArrowDown, Enter; page order read from the saved file |
| Page strip: ArrowLeft collapses | FAIL | ArrowRight on an open row moves to its child, so ArrowLeft only went back up | **check** | ArrowLeft from the row itself, then ArrowRight reopens |
| Thumbnail drag | FAIL | saved file shows the pages swapped by the drag | **check**: expected the order after a keyboard move that had not happened, and read a panel | order read from the saved file, also after reopen and resave |
| Page operations (en, de) | FAIL | the third-party oracle passed; `textShown` and `navigation.visible` false; `en-ops-2-reopened.png` shows page 2 | **check** (stale tab read) | `shows()` |
| Export then import document (en, de, served) | FAIL | `textAfterImport` false, import notice shown | **check** (stale tab read) | `shows()`, plus the imported document is saved and read back |

## Changed in the harness

- `journey-kit.ts`: `shows()`, settled `pageText`, `firstPaperBounds` (moved from `sweep-content.ts`).
- `pdf-pane-journey.ts`: the checks above; `journey-oracle.py`: `text` and `title` commands.
- New `sweep-experience.ts`, `experience-fixture.py`, `oracle-experience.py`: measured open, first page, edit and save; dark mode; phone and tablet widths; keyboard only; export and print; password; redaction; bookmarks and layers; in-place text; drag and resize. Fixture generated; **the sweep has never run**.

Already covered by existing scripts: large and Unicode files (`sweep-production.ts`), encryption (`sweep-document.ts`), page actions, images, clipboard, merge and extract (`sweep-content.ts`), annotations and forms (`sweep-annotations.ts`), find, replace, undo and history (`sweep-views-history.ts`, `sweep-controls.ts`).

## Not verified

No script has run since these edits: the editor was not served (compile lane building). Results for the landed build will replace the "Result" column.

## Served run on http://127.0.0.1:57049/ (patch 1-22 state), 2026-12-24

Full journey (`pdf-pane-journey.ts`, evidence `🗑️generated/journey-57049`, reruns `journey-57049b`):

| Check | Result | Cause | Fix |
|---|---|---|---|
| new document, incremental edit, reopen, transfer, page operations, en and de | pass | | |
| "no console errors" in new document, transfer, page operations | fail | leftover `DEBUGREFUSE` output in native-save | known, batch 2 |
| de new document, de transfer (first run) | wrong check | reader waited past 300 s for `repo` capacity | readers run in `🗑️generated/oracle-venv` (`PDF_ACCEPTANCE_PYTHON`) |
| console line `insert-text refused: completion-unconfirmed` | wrong check | belongs to the intended page-99 attempt | accepted in that attempt only |
| thumbnail drag, en and de | product fault | after a Save the drag ghosts the Pages panel itself, row 1 is invisible and takes no drop (4/4 after Save, 2/2 pass without) | pdf-host; recheck with `probe-strip-keys.ts` |
| page row folds with ArrowLeft | product fault | the tree sends a click for ArrowLeft/Right, which selects an activatable row | pdf-host |
| details, en and de | wrong check | `info` sits below the virtual tree window | scroll before looking: **not yet changed in the script** |
| page row focus visible | wrong check (likely) | programmatic `focus()` shows no focus ring | move by arrow keys first: **not yet changed** |

Experience sweep (`sweep-experience.ts`, evidence `s1-experience`, `s2-experience`, English only after the fixes):

| Check | State |
|---|---|
| open, first page, edit | 5.9 s, 5.9 s, 1.1 s on a loaded machine (3-page fixture) |
| save | 54.6 s recorded, not re-measured: may include harness waiting |
| print, password-protected open, dark mode, export | work; earlier failures were wrong checks (print needs its form submitted, the panel shell carries the dark colour) |
| redaction | asks, paints the box, then Save File produced no download within 90 s in two runs: **suspected product fault, unconfirmed** |
| bookmark, layer toggle, text edit in place, pointer drag | not decided: the paper position was computed wrong for a clipped page (`firstPaperBounds`, fixed, not rerun) |
| phone, tablet | script could not find the Page tab after narrowing; on a phone, Open File is under the "Panel" button |
| Tab focus ring | "Editor", "Open File…", "Close" showed no pixel change on focus; not verified by eye |

Renderer memory: the coordinator saw the renderer of `sweep-content.ts` reach 2000 MB after 58 s (first steps use `🗑️generated/fixtures/content.pdf`). Still to measure on the next run: after open, after paging through, after close and reopen.

### Left to run (paused on the coordinator's request, preferably on the batch-2 server)

`sweep-content` (stopped in `structure-en`: 32 pass; `inline-en/de` could not fill the object text field, possibly the same paper-position cause), `sweep-experience` (en again, de), `sweep-annotations`, `sweep-document`, `sweep-views-history`, `sweep-controls`, `sweep-production` (`heavy-100mb` fixture missing), the rest of the timings (page turn, zoom, largest fixture), and the failed `pdf-pane-journey` steps `details-*` and `a11y-*`.

Run: `PDF_PANE_URL=<address> sh sweeps-served.sh <tag>`.
