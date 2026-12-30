# Live user test of the published PDF editor, 2026-12-28

## Setup

- Build under test: `/Users/ueli/Documents/pdf.semio-tech.com` (read-only, `git status` clean afterwards). `index.html` is dated 2026-12-27.
- Served by T/serve-pages-static.ts through the driver T/live-user-test-repl.ts on `127.0.0.1:6391`.
- Headless Chromium (Playwright, `--in-process-gpu`), one browser, one context, 1440x900 unless stated. macOS, 16 GB.
- A release compile was running on the same machine, and the network was localhost. Timings are indicative only.
- Documents: T/live-user-test-fixtures.py. Second reader: T/live-user-test-inspect.py (PyMuPDF and pypdf strict).
- `report.pdf` is 3 pages, 61 kB: text, subset embedded font, image, vectors, text field, checkbox, combo box, note, highlight, link, outline.
- Screenshots and saved files: `G = T/🗑️generated/live-user-test/`.
- `B` below is `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`.
- "Current source" is the working tree on 2026-12-28. It was read, not built or run. "Unknown" means the cause was not located.

## Measured times

| What | Time |
| --- | --- |
| Cold load to ready beacon (UI visible by 1.5 s) | 3.06 s |
| Warm reload to ready | 1.03 s |
| First contentful paint (the "Loading" line) | 28 ms |
| Decoded transfer on cold load (47 requests, renderer 11.8 MB) | 18.1 MB |
| Open by picker: `scan.pdf` 237 kB / `report.pdf` / `big-300.pdf` 252 kB | 1.1 s / 2.3 s / 9.3-9.4 s |
| Open by drop: `report.pdf` | 2.6 s |
| Reopen saved files | 2.9-4.3 s |
| Zoom button click to repaint | 0.30-0.65 s |
| Zoom by Cmd+= / Cmd+- | 0.77 s / 0.56 s |
| Undo / redo | 0.38 s / 0.38 s |
| Replace all, 11 runs | 2.1 s |
| Cmd+S to download | 0.06-0.42 s |
| Next page on `big-300.pdf` (then the editor died) | 3.2 s |

## Ranked defects

### 1. Save fails after ordinary edits (data loss)

- Repro: open `report.pdf`, do any one of Insert page after, Remove page, Move page later, Add note, Add free text, or fill the field `fullname`. Press Save.
- Observed: toast "The file could not be saved." Console: `shell.documentTransfer.file-save-failed ... OwnershipLimit: original construction failed in its native child`. No download.
- Saves that succeeded on the same file: unchanged, text edit, rectangle, rotate, title, insert page then undo.
- The same edits saved correctly on simple generated files (`v-*.pdf`) and on a blank document. Filling a single text field saved correctly (`G/saved-form-simple.pdf` holds the value).
- Variants that changed the outcome for Insert page: removing all form and annotation data, or the link, made it pass. Removing the outline did not. The exact trigger is not isolated.
- Screenshot: `G/save-failed.png`.
- Source: unknown. The message text was not found as a literal in `*.rs`/`*.ts`. Save path is `B/✏️editor/💾️native-save/`.

### 2. A 300-page text document kills the editor on first interaction

- Repro: open `big-300.pdf` (300 pages, 252 kB), click Next page or enter page 200.
- Observed: `guest linear memory at 340000768 B - 63% of the 536870912 B budget`, then `memory allocation of 5 bytes failed` and `wasm unreachable`. Navigation, zoom, insert and Save all fail afterwards. The page area stays blank with a stalled bar. No message to the user says the editor is dead. Seen 2 of 2 times with interaction.
- In one earlier run without navigation, Add note then Save produced no download within 40 s.
- Screenshot: `G/big-goto200.png`.
- Source: unknown.

### 3. A password-protected PDF never opens with the correct password

- Repro: open `encrypted.pdf` (AES-256, 570 kB), type `secret`, press Enter.
- Observed: the dialog closes, the empty state stays, and a banner reads "stdio-pdf has not answered "an interaction" for 156 s". No pages after more than 150 s. A wrong password is reported correctly within 3 s.
- Screenshots: `G/encrypted-after.png`, `G/reopen-encrypted.pdf.png`.
- Source: unknown.

### 4. A 15 MB PDF never opens, and progress is hidden

- Repro: open `bigfont.pdf` (3 pages, full Arial Unicode embedded).
- Observed: after 171 s the task still shows `15228730/15228731` bytes. The page keeps saying "Open a PDF or drop it here". The only sign is a new "Tasks" tab in the bottom bar.
- Screenshots: `G/bigfont-after90.png`, `G/bigfont-tasks-later.png`.
- Source: unknown.

### 5. Inserting a photo crashes the editor or is refused

- Repro: new document, Insert image, drag a rectangle, choose `photo.jpg` (2400x3200, 233 kB).
- Observed: "Import of photo.jpg cancelled" and "The editor was reopened from the saved document after an error. Check your most recent changes". Console: `operation output payload extent exhausted`, `actor-instance-lost`. Seen on 2 fresh documents.
- On `report.pdf` with edits: `import-media is refused ... cold mutation could not produce its post root` and "could not be shown in time".
- A 320x200 PNG inserted fine.
- Also: the Insert image button opens no picker. It only arms a drag on the page, and nothing on screen says so.
- Screenshots: `G/image-fresh-jpg.png`, `G/insert-image-drag.png`.
- Source: the refusal is raised at `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️operation-wire/📦️output/🦀️.rs:50`. Fixed or not: unknown.

### 6. Two quick view clicks crash the editor

- Repro: open `report.pdf`, click Zoom out, then at once Fit page.
- Observed: `InvariantViolated: transient publication became stale before commit`, `actor-instance-lost`, "The editor was reopened...", and a blank drop-zone overlay for a moment. Crashed in 2 of 3 runs (with and without a 4 s wait after open). With 1 s between the clicks it did not crash.
- Screenshots: `G/fit-page.png`, `G/fit-page-later.png`.
- Source: raised at `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/🌫️transient-and-interaction-stores/🦀️.rs:270`. Fixed or not: unknown.

### 7. Scanned pages are not displayed

- Repro: open `scan.pdf` (one full-page 2400x3200 JPEG).
- Observed: "Some content on this page is preserved but not displayed or editable here." and a blue box labelled `fzImg0`, unchanged after 8 s. Thumbnail is blank.
- Screenshot: `G/t-scan.pdf.png`.
- Source: appears fixed, not verified. `B/✏️editor/🖼️page/🔆️image-preview/🦀️.rs:19-22` and `:44-55` hand large JPEGs to the canvas host. The file was modified 2026-12-28 19:08.

### 8. Transparency and blend mode are ignored, so highlights hide the text

- Repro: open `report.pdf`, look at the title.
- Observed: the highlight is opaque yellow and "Quarterly Report" is invisible. PyMuPDF shows the text (`G/reference-report-p1.png`).
- Screenshot: `G/open-report.png`.
- Source: not fixed. `B/✏️editor/🖼️page/🧭️geometry/🦀️.rs:76-84` applies line settings from ExtGState and skips `fill_alpha`, `stroke_alpha` and `blend_mode`.
- Inferred: every transparent object is affected, including the app's own watermark. Not tested.

### 9. Cmd+F opens a command search, not Find

- Repro: open `report.pdf`, press Cmd+F, type `lazy dog`.
- Observed: full-screen shell search with "No results found." although the words are on every page.
- Screenshot: `G/find-typed.png`.
- Source: not fixed. `B/✏️editor/🖼️page/🔭️view/🎬️actions/🦀️.rs:16` binds `mod+g` but no `mod+f`.

### 10. Most tools are hidden in a 135 px strip

- Repro: first load at 1440x900.
- Observed: "Navigate and find" shows only the view rows and the "Find and replace" heading. Find, text, shapes, images, form fields, page tools and stamps need scrolling inside a 133 px window with no visible scrollbar.
- Screenshots: `G/cold-ready.png`, `G/find-scrolled.png`, `G/insert-image-pressed.png`.
- Source: not fixed. `B/✏️editor/🖼️page/🪟️windows/🦀️.rs:331` gives the view controls 0.2 of the column (tablet `:347`, 0.18).

### 11. Saved files are not compressed

- Repro: open `report.pdf` (60,826 bytes), press Save.
- Observed: 571,234 bytes. Flate streams are stored blocks (`78 01 00`): a 326,960-byte font stream is written as 326,991 bytes (was 16,139), the image as 192,021 (was 2,495).
- Evidence: `G/saved-edit.pdf`, script `G/streams.py`. Both readers open it.
- Source: not fixed. `B/✏️editor/💾️native-save/🗜️stored-flate.rs:1,28`, used at `🌊️graph-writer.rs:181`.

### 12. Fast clicks are silently dropped

- Repro: click Zoom in 4 times, 150 ms apart.
- Observed: 125 %. The same 4 clicks with pauses give 125, 150, 200, 300 %. Next page clicked twice quickly lands on page 2.
- Source: unknown.

### 13. Form fields are invisible and cannot be typed into on the page

- Repro: open `report.pdf`, scroll below the shapes.
- Observed: three fields with no highlight or outline. Clicking one shows an inspector headed "Annotation" with X/Y/colour and, far down, "Field value". Typing on the page does nothing. The Text layer lists them as "Annotation".
- Screenshots: `G/forms-view.png`, `G/form-click.png`, `G/form-filled.png`.
- Source: unknown.

### 14. Drop replaces unsaved work without asking

- Repro: open `report.pdf`, Insert page after, drop `scan.pdf`.
- Observed: "Opened scan.pdf" with no prompt. New, by contrast, asks "Unsaved changes".
- Not checked: whether the edit can be recovered from "Documents on this device"; whether Open by picker asks.
- Screenshots: `G/drop-over-dirty.png`, `G/new-after-edit.png`.
- Source: unknown.

### 15. A truncated file opens as if complete

- Repro: open `broken.pdf` (first 900 bytes of `report.pdf`).
- Observed: "Opened broken.pdf", 1 page instead of 3, no warning.
- Screenshot: `G/open-broken.pdf.png`.
- Source: unknown.

### 16. Keyboard shortcuts render as one run-on line

- Repro: click Keyboard shortcuts.
- Observed: `mod+=: Zoom Inmod+-: Zoom Outmod+0: Fit Pagepageup: Previous Page...`, clipped at the window edge, only 6 entries visible.
- Screenshot: `G/shortcuts.png`.
- Source: partly fixed. `B/✏️editor/🖼️page/🧭️view-controls/🧰️tool-rows/🦀️.rs:39-80` now spells out Command/Control. `:135-145` builds one line per entry; whether the layout renders correctly is unknown.

### 17. Developer operations and internal names are shown to users

- The Command menu lists "Set Mesh Reference", "Set Indirect Object", "Set Trailer Entry", "Set Glyph" and similar (`G/cmd-print-document.png`).
- Bottom bar: `s.stdio.pdf@1.7/*#editor`. Thumbnails: `(68x96)`. Images: `fzImg0`.
- Print exists only as "Print..." inside that long menu, with page and extra fields. Cmd+P did nothing in the app. Sending to the dialog was reported ("Sent to the print dialog"); the printed output was not checked.
- Source: unknown.

### 18. German and visual polish

- Command categories stay English: Document, History, Edit, Transfer (`G/dark-report.png`).
- "Trapped" is translated "Überfüllt" (`B/✏️editor/🖼️page/🔎️inspector/🦀️.rs:545`, not fixed).
- Truncated labels: "Navigieren und S...", "Lesezeichen für diese Seite h" (`G/de-report.png`).
- The app logo draws over toasts and makes the text unreadable (`G/image-fresh-jpg.png`, `G/replace-all.png`).
- "Start with a blank document" carries a close (X) icon.
- Disabled and enabled controls are both pale grey and hard to tell apart.
- A new rectangle is solid black and covers the text under it (`G/reopen-saved-o-rect.pdf.png`).
- Rotation in the inspector is a free number field. Rotate left/right exist only in the Pages panel after a page is clicked.

### 19. Narrow viewport (390x844)

- Observed: window tabs overflow and are cut off ("...ignatures"), thumbnails and inspector are not visible, "Panel" shows only the raw artifact tree (`Page 1 4 fields`, font resource names). Opening and reading work, no horizontal page overflow.
- Screenshots: `G/mobile-report.png`, `G/mobile-panel.png`.

## What worked

- Cold and warm start, open by picker and by drop, German and dark theme detection.
- Inline text editing with umlauts, curly quotes and the euro sign; the saved file holds the text.
- Find in document, replace all, undo/redo, wheel scroll, Ctrl+wheel zoom.
- Thumbnail drag reorder; insert, remove, move and rotate on screen.
- Shapes, freehand, text field and checkbox on a blank document, all saved.
- Export PDF File (`document.pdf`), Cmd+O, Cmd+S.
- New asks before discarding unsaved changes.
- No console errors during normal open, edit and view actions outside the defects above.

## Inferences, not observations

- Defects 2, 3, 4 and 5 look like guest memory or payload budget limits. Not proven.
- `image-preview` limits previews to 256 px on the long edge (`:16`, `:92`), so large pictures may look soft. Not judged visually.

## Not covered

- Saved files after shapes on `report.pdf` were reopened in the app but not inspected with the second reader.
- Compare, merge, extract, redaction, remove hidden information, protect, signatures, attachments, layers, outline editing, stamps, watermark.
- Text selection and clipboard, PNG/SVG export, "Export Document", "Import Document".
- WebKit, Firefox, tablet, touch editing, screen reader, a full keyboard-only editing journey (only Tab order for 30 stops, Cmd+O, Cmd+S, shortcuts list).
- Real network conditions. Timings were not repeated on an idle machine.
