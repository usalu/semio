# 📋 PDF 1.7 editor: feature audit from code (2026-12-23)

Read-only. No build, test or git command was run. Source reading only, so "supported" means the code path exists and a visible control reaches it. Nothing was clicked in a running app.

## Abbreviations

- `B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`
- `E` = `B/✏️editor`, `P` = `E/🖼️page` (paths below are relative to `B`)
- `FW` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`
- "Carried" = taken from the 2026-12-22 matrix or the 2026-12-23 notes and not re-opened this session. Line numbers for carried rows are not given.
- "Visible" = a button, field, toggle or row in a window of the default layout or a menu a user can open. "Command only" = reachable only through the command palette, an action argument or an agent.

## What changed since 2026-12-22

Rows the old matrix called missing that are now supported: drag move and resize with handles, click-to-place insert, in-place text edit, shapes (ellipse), JPEG insert, text blocks, find and replace (visible), layers window, outline editing, attachments with picker, annotation markup from selected text, form creation by click, redaction apply, text/SVG/PNG export, viewer with real pages, sync of metadata with XMP, continuous page scroll with fit width.

Rows still missing: freehand ink (the button draws one fixed stroke), page crop by drag, digital signature validity and signing, OCR, comparison, headers and footers, two-page view, presentation mode, recent page position, font file upload.

## Matrix

| # | Feature | Status | Visible control | Evidence (file:line) | Search terms and folders, or note |
|---|---|---|---|---|---|
| **Document lifecycle** | | | | | |
| 1 | Open local PDF | Partial | Framework open | `B/🚪️io/📥️import/🔁️controlled/🦀️.rs:91` (size ceiling = `NATURAL_SOURCE_MAXIMUM_BYTES`) | Larger files refused; ceiling value not opened here |
| 2 | New blank document | Supported | Framework | Carried (`E/🦀️.rs:251`) | |
| 3 | Save, incremental append | Partial | Save | `E/💾️native-save/🧱️program.rs:24` (`Route` enum), `E/🧭️save-cause/🦀️.rs:56` (`save-rewrites-*` codes) | Unsigned opened files: page insert, delete, reorder need a second Save after an announced rewrite; signed files are never rewritten |
| 4 | Save, full rewrite | Supported | Save | Carried (`🚪️io/📤️export/🧬️encode-and-reconcile`) | |
| 5 | Undo and redo | Supported | Framework toolbar and keys | Carried (`P/✏️set-page-content`, restores whole page) | Whole-page restore, so concurrent edits can be lost (see risks) |
| 6 | Autosave | Partial | None in editor | `FW/🏛️ShellHost/📎️local-folders/🧪️tests/💾️autosave/autosave.test.ts:1-3` (autosave for a document bound to a local folder) | Searched `autosave|auto-save|autoSave` in `FW`, `B`, framework: only the local-folder test and a protocol comment. Unbound documents have no autosave |
| 7 | Crash or reload recovery | Partial | Unsaved marker, leave warning, reopen kept archive | `FW/🏛️ShellHost/🚪️close-guard/🟦️.tsx:59-74` (unsaved marker, `useBeforeUnloadGuardV1`), `FW/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:489` (reopen kept archive) | Persistent custody is inert in shipped hosts (`SAVE-RELIABILITY` note). No recovery of unsaved edits after a crash for unbound documents |
| 8 | Encryption open | Supported | Open with password prompt (browser shell) | Carried (`🔨️modules/🔐️encryption/🦀️.rs:582`) | wgpu shell has no password prompt |
| 9 | Encryption save and passwords | Partial | Protect dialog | `P/🫥️removal/🦀️.rs:15` (protection dialog), save reads both passwords from custody: `B/🔨️modules/🔐️encryption/🦀️.rs:748` | Risk from 12-22 (owner password replaced on full rewrite) not re-verified; incremental append keeps the original security dictionary |
| 10 | Remove protection | Supported | Inspector, "Remove protection" | Notes 2026-12-23 (`FORMS-MERGE-EXPORT`) | Carried |
| 11 | Metadata (Info and XMP, both ways) | Supported | Details pane, page actions | Notes 2026-12-23 (`with_synchronized_metadata`) | Carried. Non-standard XMP prefixes not recognised |
| **Pages and view** | | | | | |
| 12 | Continuous page scroll | Supported | Canvas wheel, page window | `P/🔭️view/🪟️page-window/🦀️.rs:41` (`page_spans`), `:91` (`wheelPans: true`) | Only mode; no toggle |
| 13 | Two-page or facing view | Missing | None | Searched `two.?page|facing|two_up|spread` in `B` (hits only in lift and xref, unrelated); no `ZoomMode` or layout beyond `P/🔭️view/🦀️.rs:43-48` (`Factor`, `FitPage`, `FitWidth`, `ActualSize`) | Searched `B` and `FW` for "two-page" and "facing": not in the PDF tree |
| 14 | Fit page | Supported | View controls | `P/🧭️view-controls/🦀️.rs:200` (button), `P/🔭️view/🦀️.rs:164` | |
| 15 | Fit width | Supported | View controls | `P/🧭️view-controls/🦀️.rs:201`, `P/🔭️view/🦀️.rs:165`, `:230` | |
| 16 | Actual size and zoom in/out | Supported | View controls | `P/🧭️view-controls/🦀️.rs:197` (zoom out), `:199` (zoom in), `:202` (actual size) | Zoom level shown as text |
| 17 | Page navigation and page number box | Supported | View controls | `P/🧭️view-controls/🦀️.rs:186` (previous), page field (`pdf-view-page`, go-to-page on blur or commit) | |
| 18 | Thumbnails with drag reorder | Supported | Default layout, left stack | `P/🪟️windows/🦀️.rs:309` and `:327` (thumbnails window in stacks), `P/🔭️view/🖼️thumbnails/🦀️.rs:13,17` (drag payload, definition) | |
| 19 | Find in document | Supported | View controls, "Find in document" field | `P/🧭️view-controls/🦀️.rs:206` (match case), `:210` (find field), `:211-212` (previous and next), `P/🔭️view/🎬️actions/🦀️.rs:12` (`mod+g`, `mod+shift+g`) | Search covers visible layers only unless "hidden layers too" |
| 20 | Replace in document | Supported | View controls | `P/🧭️view-controls/🦀️.rs:215-221` (replacement, replace, replace all, replace all including hidden layers) | |
| 21 | Presentation mode | Missing | None | Searched `presentation|fullscreen|full_screen` in `B`: only the viewer "page mode" text field (`P/🔎️inspector/🦀️.rs:348`) and preference keys (`P/🎬️actions/🦀️.rs:142`). `FW/🏛️ShellHost/🟦️.tsx:339-340` is an OS window fullscreen toggle, not a slide view | No full-screen page presentation with navigation |
| 22 | Recent page position on reopen | Missing | None | `P/🔭️view/🦀️.rs:102` (`page: 0` in the default view state, ephemeral) | Searched `remember|persist|restore.*page|last.*page` in `B`: no store of view state per document |
| 23 | Context menu (right-click) | Partial | Right-click on canvas | `FW/📐️Canvas2dHost/🟠️context-menu/🟦️.tsx:14-43` (menu id `canvas2d`, no PDF rows), falls back to `FW/🏛️ShellHost/🖼️canvas-footer/🟢️build-shell-context/🟦️.tsx:21-50` (active window's palette actions plus "open palette") | Searched `context.?menu|right.?click` in `B`: no PDF menu spec. Rows are the generic palette actions only, no page or object menu |
| 24 | Shortcuts help | Missing | None | Keys are declared per action: `P/🔭️view/🎬️actions/🦀️.rs:11-12` (`VIEW_KEYBINDINGS`), shown in menus (`build-shell-context`, `shortcut: action.keys`) | Searched `shortcut|keybinding|keyboard help|shortcuts` in `B` and `FW`: only the repo dashboard has keyboard help, not the PDF editor |
| **Text** | | | | | |
| 25 | Select text by character range | Missing | None | Selection is per object: `P/🖐️manipulation/🦀️.rs:175` (`press`), `:262` (`marquee_hits`), `P/♿️text-layer/🦀️.rs:60` (rows are objects) | Searched `caret|char_range|glyph_range|selection_start` in `B`: no character caret or range |
| 26 | Select text by dragging | Partial | Canvas marquee | `P/🖐️manipulation/🦀️.rs:243` (marquee release), `:262-269` (whole text runs and blocks under marquee) | Selects whole runs, not characters. Text blocks taken as one (note 12-23, `CONTENT-OPERATIONS`) |
| 27 | Copy text | Partial | Framework copy (mod+c) | `P/📋️clipboard/🦀️.rs:106` (`readable`), `:125` (`separator`, inferred spaces and newlines), `:146` (`selection`), `:336` (`copy`) | Copies selected text runs as plain text, not a character range |
| 28 | Markup text by dragging | Partial | Inspector "Highlight text" and related rows | `P/🔎️inspector/🦀️.rs:141` (text object highlight, underline, etc.), `P/✍️authoring/🦀️.rs:114-125` (quads from selected text via `quads_of`), `:280-283` (fixed-size rows for highlight, underline, strike-out, squiggly) | Needs run selection first; no drag over characters |
| 29 | Edit text in place | Partial | Enter, double click, text field overlay | `P/🔭️view/🎬️actions/🦀️.rs:11` (`edit-text`, `commit-text-edit`), `P/🔭️view/🦀️.rs` view tools, notes (`CANVAS-MANIPULATION`) | wgpu field has no caret movement, selection or IME (note 12-23) |
| 30 | Insert text by click | Supported | Insert row, "Insert text" toggle | `P/🧭️view-controls/🦀️.rs:10` (`PLACEMENT_KINDS`), `:39` (`placement_call`, "text" to `insert-text`) | |
| 31 | Multi-line text and text block | Partial | Inspector long text, wrap width | `P/🖱️object-edits/✍️text-edits/🦀️.rs:191` (`BlockRuns`), notes 12-23 (`set-text-block`) | Lines separated by line-break operators only; no reflow engine |
| 32 | Font list and style | Supported | Inspector font row | `P/🔎️inspector/🦀️.rs:198` (`font_choices`), `:207` (`font_row`); text-style fields (notes) | Font list = run's font, standard 14, fonts already in the file |
| 33 | Font file upload or embedding | Missing | None | Searched `font.*(pick|upload|file)|Type0|embed.*font` in `B`: no picker; only an artifact-id font reference (carried, `P/📄️document-edits/🦀️.rs:6`) | |
| 34 | Umlauts and Latin-1 (WinAnsi) | Supported | Insert and edit | `P/🧮️content-ops/🦀️.rs:28` (`ensure_font`, Helvetica fallback) | |
| 35 | Non-Latin text entry (new text) | Partial | Insert and edit text | `P/🧮️content-ops/🦀️.rs:28,166` (`refuse_shaping`), `B/🔨️modules/🔤️fonts/🧩️embedding/🦀️.rs:18` (bundled Hebrew), `:19` (bundled CJK subset, Simplified Chinese), `:93` (`needs_shaping` ranges) | Shaping scripts refused (Arabic, Indic, Thai, Khmer and other ranges in `:93-97`). Japanese and Korean not covered by the bundled subset |
| 36 | Right-to-left text | Partial | Edit existing run | `P/📝️page-text/🦀️.rs:190` (`shown_run`), `:252` (refusal when the run's font cannot show it) | Only in runs whose font already has the glyphs; no bidi algorithm for mixed text; joining letters refused for new text |
| 37 | Find and replace inside text | Supported | View controls | Item 20 | |
| **Objects, images, graphics** | | | | | |
| 38 | Move, resize, handles by drag | Supported | Canvas drag, 8 handles | `P/🖐️manipulation/🦀️.rs:10` (handle radius, touch 22 px), `:175` (`press`), `:220` (`drag`), `:227` (`release`) | Keyboard nudge also (arrows, shift+arrows) |
| 39 | Delete object | Supported | Delete key, Delete action | `P/🧭️view-controls/🦀️.rs` (`deletion_calls`), view key `delete` | |
| 40 | Arrange, align, distribute | Supported | Inspector "Arrange" row | `P/🖱️object-edits/🔀️arrange` (notes) | Alignment follows page rotation |
| 41 | Insert image (PNG, JPEG) | Supported | Insert row, inspector replace button | `P/🧭️view-controls/🦀️.rs:10` ("image"), `E/📄️document/🖼️image-authoring/📂️picker-work.rs:56` (PNG), `📸️jpeg.rs` (notes) | Picker size limit 512 KiB (note 12-23). PNG stretched to box |
| 42 | Image save (extract one image) | Supported | Inspector "Save image" | `P/🪟️windows/🦀️.rs:392` (`pdf-save-image` row for image objects), `P/🎬️actions/🦀️.rs:336` | |
| 43 | Bulk image extraction | Missing | None | Searched `extract.image|export.image|image-extract` in `B`: none | |
| 44 | Shapes: rectangle, ellipse, line | Supported | Insert row | `P/🧭️view-controls/🦀️.rs:10` (`rectangle`, `ellipse`, `line`), `:39` (`placement_call`) | Ellipse as four Bézier curves (notes) |
| 45 | Freehand ink drawing | Missing | Inspector "Add freehand stroke" (one fixed stroke) | `P/🔎️inspector/🦀️.rs:284` (`strokes` = fixed string built at `:272`), `P/✍️authoring/🦀️.rs:76-86` (`ink_of` parses typed points), `:135-140` (ink creation). Searched `ink` in `P/🖐️manipulation` and `P/🎬️actions`: no pointer path | Typed coordinates only, no drawing from pointer movement |
| 46 | Watermark | Partial | None visible | `P/🔖️annotation-edits/🦀️.rs:170` (`watermark` annotation kind, `fixed_print`) | Not in the authoring rows (`P/🔎️inspector/🦀️.rs:270` (`authoring_actions`)); no page-range apply |
| 47 | Page crop by dragging | Missing | Crop box as typed field | `P/🔎️inspector/🦀️.rs:453` (`pdf-page-crop-box`, text), `P/🧭️geometry/🧭️coordinates/🦀️.rs:63` (`visible_page_box`). Searched `crop` in `P/🖐️manipulation`, `P/🖱️object-edits`, `P/🔭️view`: no drag handles | |
| 48 | Page rotate | Supported | Thumbnail multi-selection | Notes 12-23 (navigation, rotate left and right) | Carried |
| 49 | Page add, delete, reorder | Supported | Insert row ("page"), thumbnails | `P/🧭️view-controls/🦀️.rs:62` (`page_call`), `P/🔭️view/🖼️thumbnails/🦀️.rs:13` (drag) | |
| 50 | Page headers, footers, page numbers, Bates numbers | Missing (automatic); Partial (by hand) | Insert text on each page | Automatic: searched `header|footer|bates|page.?number` in `B`: only index helpers (`P/🔭️view/🔢️page-number`), no stamp template. By hand: insert text at a position (`P/🧭️view-controls/🦀️.rs:39`) | |
| 51 | Page labels | Partial | None | `B/🔨️modules/⬇️lift` (catalog and page modules) (read), merge and extract carry labels (notes). Searched `page.?label` in `B`: no inspector edit row | Preserved on merge and extract, not editable |
| 52 | Annotations: note, free text, stamp | Supported | Inspector "Add note", "Add free text", "Add stamp" | `P/🔎️inspector/🦀️.rs:277-279` | |
| 53 | Annotations: highlight, underline, strike-out, squiggly | Supported | Inspector rows; text object actions | `P/🔎️inspector/🦀️.rs:280-283`, `P/✍️authoring/🦀️.rs:114-125` | From selected text quads (see item 28) |
| 54 | Redaction: mark, apply, hidden information | Supported | Inspector "Mark for redaction", apply action with confirmation | `P/🔎️inspector/🦀️.rs:285`, `P/🧽️redaction/🦀️.rs:176` (`hidden_information`), `P/🫥️removal/🦀️.rs:22` (confirmation) | Embedded fonts may still reveal characters (`P/🫥️removal/🦀️.rs:69`) |
| 55 | Form fields: create and fill | Supported | Inspector "Add ..." rows, field editor | `P/🔎️inspector/🦀️.rs:290` (`create-form-field`), `P/✍️authoring/🦀️.rs:469` (signature fields refused) | Carried for fill |
| 56 | Comments list | Supported | Comments window | `P/💬️comments/🦀️.rs:42` (`comments`), `:51` (`comment_line`) | |
| 57 | Links: create, follow | Supported | Inspector link row; Mod+click; "Follow link" in text layer | `P/🧭️navigation/🦀️.rs:11` (`EXTERNAL_SCHEMES`: http, https, mailto), `P/♿️text-layer/🦀️.rs:114` ("Follow link" row), `P/🖐️manipulation/🦀️.rs:531` (`followed_link`) | Other schemes refused |
| 58 | Outline (bookmarks) | Supported | Outline window | `P/🗂️panels/🦀️.rs:110` (`render_outline`), `:116-117` (add bookmark for this page), `P/🧭️navigation/🦀️.rs:29` (`destination_target`) | Edit, indent, move in the panel (notes) |
| 59 | Named destinations | Supported | Outline and destinations | `P/🧭️navigation/🦀️.rs:29`; framing checked against PDF.js (notes) | |
| 60 | Layers (optional content) | Supported | Layers window (show and hide; default visibility edit) | `P/🧅️layers/🦀️.rs:20` (`new`), `:36` (`shows_group`) | `/OC` on images, forms and annotations kept (notes) |
| 61 | Attachments: add, download, describe, remove | Supported | Attachments window | `P/🗂️panels/🦀️.rs:179` (`render_attachments`), `:184` (add with file picker, `extra` = `pick`), `:201` (description row) | |
| 62 | Merge PDFs | Supported | Page operations, merge picker | `P/✍️authoring/🦀️.rs` (merge), `P/✍️authoring/🧳️carry` (outlines, labels, attachments, optional content) | Protected source takes the open-password envelope; merged outlines appended at top level |
| 63 | Extract pages | Supported | Page operations, extract | `P/✍️authoring/🧳️carry` (notes) | XMP and info kept; optional content carried whole |
| 64 | Insert or replace page from PDF | Supported | Page operations | Carried (`P/✍️authoring`) | |
| **Viewing, markup, verification** | | | | | |
| 65 | Read-only viewer | Supported | Viewer app | `B/👁️viewer` (notes 12-23: pages, thumbnails, zoom, navigation, search, outline, layers, links, attachment download) | No edits |
| 66 | Digital signature: detection and notice | Partial | Notice text; "Remove signatures" action | `B/🧬️schema/📸️snapshot/🔏️signature/🦀️.rs:50` (`inspect`), `:43` (`uncovered_notice`), `P/🎬️actions/🦀️.rs:110,281` (`remove-signatures`) | Detects signed files and warns that edits are not covered |
| 67 | Digital signature: validity display | Missing | None | Searched `digest|sha|verify|ByteRange|certificate|rsa` in `B`: no byte-range digest, no certificate or chain check. Hits are encryption key derivation and test fixtures only | A signed file is reported as signed, never as valid or invalid |
| 68 | Digital signature: signing | Missing | None | Searched `sign_with|signing|sign_document|certificate` in `B`: none | |
| 69 | Document comparison | Missing | None | Searched `compar(e|ison)|diff.*pdf` in `B`: product code has none; hits are an oracle and a test generator | |
| 70 | OCR of scanned pages | Missing | None | Searched `\bocr\b|tesseract` in `B`: only a redaction test name | |
| 71 | Accessibility: screen reader | Partial | Text layer window | `P/♿️text-layer/🦀️.rs:55-60` (one line per object, reading order) | No structure tree or alt text |
| 72 | Keyboard operation | Partial | Keys and fields | `P/🔭️view/🎬️actions/🦀️.rs:11-12` (view keys), arrows nudge (`P/🖐️manipulation`) | Canvas objects not cycled by keyboard |
| 73 | Touch | Partial | Coarse pointer handles | `P/🖐️manipulation/🦀️.rs:10` (22 px touch radius) | Not verified on device |
| 74 | Print | Partial | Inspector "Print the document" | `P/🔎️inspector/🦀️.rs:180`, `P/🎬️actions/🦀️.rs:105` (`print-document`). Notes: browser prints through a hidden frame; wgpu shell refuses | |
| 75 | Export text, SVG, PNG | Supported | Inspector "Security and export" | `P/📤️export/🦀️.rs:40` (`export_text`), `:167` (`export_svg`), `P/🖼️page-picture` (PNG) | PNG draws text as bars (notes). No progress or cancel for PNG |
| 76 | English and German | Supported | All windows | `P/🪟️windows/🦀️.rs` and `P/🧭️view-controls/🦀️.rs:181` (labels in both languages) | |
| 77 | Progress and cancel for long jobs | Partial | Save, merge, extract jobs | `E/💾️native-save/🧾️job.rs` (save job), notes (`extract-pages` with progress) | PNG export and some extracts have no progress |
| 78 | Multi-user editing | Partial | Presence layers | `E/👥️presence` (carets, selection) | Page-level content writes can overwrite a concurrent edit (12-22 risk 5, carried) |

## Silent loss and correctness risks (carried, not re-verified unless noted)

1. Save may replace the open password of an encrypted file on a full rewrite (row 9).
2. A file with an incremental save keeps deleted content in the file (retained bytes). Users deleting sensitive text may not expect this. The inspector notice exists (notes 12-23, `R6`).
3. Page insert, delete, reorder need a second Save on opened files (row 3). A first Save writes nothing and announces the rewrite.
4. `set-page` text collapse (12-22 risk 2) carried; `set-page-content` restores whole pages (row 5).

## Top 15 gaps by user value (rough size)

Ranked by value to an Acrobat-class user, then effort.

1. Character-range text selection, copy and markup: rows 25, 26, 28. Size L.
2. Digital signature validity display and signing: rows 66 (partial), 67, 68. Size L.
3. Headers, footers, page numbers and Bates stamps with a range: row 50. Size M.
4. OCR of scanned pages (behind an interface): row 70. Size L.
5. Freehand ink drawn with the pointer: row 45. Size M.
6. Page crop by dragging: row 47. Size M.
7. Autosave and recovery for documents not bound to a local folder: rows 6, 7. Size M.
8. Non-Latin text entry, shaping scripts and right-to-left for new text: rows 35, 36. Size L.
9. Font file upload and embedding: row 33. Size M.
10. Document comparison: row 69. Size L.
11. Print in the wgpu shell and progress for PNG export: rows 74, 77. Size M.
12. Two-page (facing) view: row 13. Size M.
13. Presentation mode: row 21. Size M.
14. Context menu with PDF rows (page and object): row 23. Size S.
15. Recent page position per document and shortcuts help overlay: rows 22, 24. Size S.

Also open but smaller: watermark across pages (row 46, S), bulk image extraction (row 43, S), page labels editing (row 51, S).

## Search scope and terms

- Folders searched: `B/✏️editor` (all of `P`, `E/💾️native-save`, `E/📄️document`, `E/🧰️kit`, `E/🫧️transient`, `E/🎭️modes`), `B/🔨️modules` (fonts, encryption, lift), `B/🚪️io`, `B/🧬️schema`, `B/👁️viewer`, the plugin root `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf`, and `FW` (shell host, Canvas2d host, surface menu, close guard, local folders).
- Terms searched: ocr, header, footer, watermark, crop, signature, ByteRange, digest, verify, compare, comparison, freehand, ink, bidi, rtl, shaping, fit width, two-page, facing, spread, continuous, presentation, fullscreen, recent, remember, persist, restore, context menu, right-click, shortcut, keybinding, keyboard help, autosave, recover, draft, caret, char range, selection start, extract image, attachment, font upload, font picker, Type0, embed font, bates, page label, page number.
- Not checked: wgpu shell internals beyond the notes, the framework's undo and redo implementation, and any running app.

## Verification state

The 2026-12-23 notes record failing or unrun editor tests (3 failed out of 162 in the page-editor suite at 07:55, then several suites not run). Status here is from code, not from test results.
