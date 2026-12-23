# 🔎️ XLSX feature verdicts for the "partial" and "not verified" items

2026-12-23. Read-only static audit of the merged view, no build, no run, no source edits.
Source root: `/private/tmp/claude-501/s/738254330466/scratchpad/feature-audit-merged`.

Abbreviations used below (absolute prefixes in the merged root):

- `X` = `…/x` (the xlsx plugin tree)
- `B` = `X/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`
- `E` = `B/✏️editor`
- `S` = `X/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict`, `T` = `…/🌉️transitional`
- `R` = `…/r/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, grid = `R/🧮️Interpreter/🧮️cell-grid`

Verdict words: **Present** (traced from user action to saved result), **Partial** (a real part is missing, named), **Absent** (no authored path), **Gap** (confirmed missing or wrong behaviour, with what to build).

Runtime behaviour is unverified for every item. A few source claims in `feature-inventory-1223.md` were wrong and are corrected in section "Corrections to the inventory".

---

## 1. Data validation: stop-type refusal on typing, paste and fill

**Verdict: Partial. Typing is refused. Paste and fill are not checked.**

- Typing: `set-cell` → `xlsx_set_cell_emit_fields_in` (`E/✒️cell-edit/🦀️.rs:95`) calls `cell_rules::check_entry` (`E/✒️cell-edit/🦀️.rs:107`). `check_entry` (`E/🛡️cell-rules/🦀️.rs:445`) maps the rule's `errorStyle` to `ValidationStyle` (`:477-481`, default `Stop`). For `Stop` it returns `Err` with `VALUE_REJECTED` (`:483-488`), so the entry is refused. Warning and information return `Ask` and a confirmation dialog (`:490-493`).
- Paste: the grid paste plans cell writes with `xlsx_plan_cell_entry` directly (`E/📋️clipboard/🦀️.rs:599`). It never calls `check_entry`. `check_entry` has one caller (`cell-edit:107`).
- Fill: `Run::step` writes values through `clipboard::plan_values` (`E/🖌️fill/job.rs:118`, which uses `plan_moved` at `E/📋️clipboard/🦀️.rs:506-515`). No validation check.
- Not affected: find/replace and CSV import write through their own paths and were not checked against validation either. Treat as not verified.
- Note on parity: Excel's documented behaviour is that paste bypasses validation. Check the target behaviour for fill before treating the fill gap as a defect.

**Gap (typing is correct; the gap is paste and fill).** Build: route each planned value of `plan_values` and the paste plan through `check_entry`-equivalent logic, or a shared `check_values(snapshot, entries)` in `E/🛡️cell-rules/🦀️.rs`, and surface `Ask`/`Err` in `E/📋️clipboard/🦀️.rs` (paste, before `write`) and `E/🖌️fill/job.rs` (`planned`, line 73). Decide the Excel-parity rule explicitly and cover it in a language-agnostic test.

## 2. Conditional formatting: rule types read, painted, authored

**Verdict: Present for all rule types, with authoring limited to presets for colour scale, data bar and icon set.**

| Type | Read | Painted | Authored |
|---|---|---|---|
| cellIs (8 comparisons) | `E/🚦️rules/highlights.rs:` `cellIs` branch (≈ line 306) | overlay look (`highlights.rs` apply loop ≈ 412-440) | `E/🚦️rules/model.rs:124-130` |
| containsText, notContains, beginsWith, endsWith | `highlights.rs:290-293` | look | `model.rs:136-146` |
| timePeriod (presets only) | `highlights.rs:` `timePeriod` branch; non-constant → `Unsupported` | look | `model.rs:149-153` (`PERIODS` list) |
| containsBlanks/Errors and not-forms | `highlights.rs:` ~ lines 296-297 | look | `model.rs:154-157` |
| duplicateValues, uniqueValues | `highlights.rs:298-303` | look | `model.rs:158` (type only) |
| top10 (top/bottom, percent) | `highlights.rs:` `top10` branch | look | `model.rs:159-164` |
| aboveAverage (± std dev) | `highlights.rs:` `aboveAverage` branch (`:309-316`) | look | `model.rs:165-170` |
| expression | `highlights.rs:` `expression` branch | look | `model.rs:171-175` |
| colorScale (2 or 3 stops) | `highlights.rs:319-321` | fill via `blend(stops, number)` (`highlights.rs` ≈ 412) | `model.rs:176-185`, presets `SCALES` only |
| dataBar | `highlights.rs:322-333`; needs exactly 2 cfvo | `Kind::Bar` → `style.bar` → CSS gradient `R/🗜️data-window/🟦️.ts:173-178` | `model.rs:186-196`, presets `BARS` only |
| iconSet (3/4/5 sets) | `highlights.rs:334-340` | `Kind::Icons` → `style.icon` glyph at `R/🖼️view/🟦️.tsx:1004-1007` | `model.rs:197-211`, presets `ICON_SETS` only |

Painting order and overlay merge: `highlights.rs` (`Overlay`, ≈ lines 385-440). Icons are drawn as glyph plus `sr-only` label.

**Gap (authoring depth, Medium).** Colour scale, data bar and icon set can only be created from fixed presets. No custom stop colours, no custom min/max or percentile values, no custom icon thresholds, no custom bar colour beyond the preset list. The reader already accepts arbitrary `cfvo` and `color` values. Build: extend the rules form draft (`E/🚦️rules/model.rs` draft keys `value1`/`value2`/`color1..3`, `cfvo` kinds) and the dialog in `E/🚦️rules/view.rs`, and add a `conditional_rule` test per cfvo type in `E/🚦️rules/🧪️tests/🦀️.rs`.

## 3. Multi-range selection: copy, cut, clear, format, fill

**Verdict: Partial. Copy and cut are refused, clear and format work across ranges, fill silently uses the bounding box.**

- Copy and cut: `clipboard_rectangle` (`E/📋️clipboard/🦀️.rs:163-173`) accepts a selection only if it is one rectangle or disjoint rectangles that exactly tile their bounding box. Otherwise it returns `CLIPBOARD_DISJOINT_SELECTION` (`:171`). Message: "Select one continuous block of cells to copy or cut." Present and correct.
- Clear (Delete): `clear` (`E/📋️clipboard/🧹️clear/🦀️.rs:13-23`) iterates every pick (`picks.iter().any(...)`). Works across disjoint ranges, one undo step, keeps styles.
- Format: `parse_ranges` (`E/🎨️cell-format/🦀️.rs:137-139`) splits on `;`, and `FormatCells` applies to each rectangle. Works across disjoint ranges.
- Fill: `planned` (`E/🖌️fill/job.rs:73`). With no `ranges` argument it takes the picked areas and reduces them to one bounding box (`:80-86`: `reduce(min/max)`). Disjoint picks therefore fill every cell of the bounding box, including cells the user did not select. With two explicit ranges it treats them as source and destination (`:90-92`). With three or more it refuses (`:97`).
- Renderer drag fill always sends explicit ranges (`R/🖼️view/🟦️.tsx:634-639`). How keyboard Ctrl+D and Ctrl+R reach `planned` without ranges was not traced.

**Gap (High, data impact).** Fill on a disjoint selection writes outside the selection. Build: in `planned`, when the picks do not tile their bounding box, refuse with a new notice (e.g. `stdio.xlsx.fill.disjoint-selection`, EN/DE) in `E/🖌️fill/job.rs`, and add a test next to `E/🖌️fill/🧪️tests/`. For a multi-range fill that the user actually wants, plan per rectangle instead.

## 4. Inbound paste of external HTML and TSV

**Verdict: Partial. Plain text is parsed as TSV with typed values. HTML is never read. Display formats are not parsed.**

What happens, step by step:

1. Capture: the renderer reads `clipboardData.getData("text/plain")` only (`R/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts:205-206`). No `text/html` read exists anywhere in the merged tree.
2. Transport: the text becomes the `systemText` argument (`R/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts:140-152`).
3. Parse: `parse_tab_separated` (`E/📋️clipboard/🦀️.rs:252-300`). Handles tab separators, CR, LF and CRLF row ends, RFC-4180 quoted fields with `""` escapes and embedded newlines, and no empty trailing row. Capacity is limited by `MAX_CELLS`.
4. Type: `decode` (`E/📋️clipboard/🦀️.rs:801-806`). Each field is checked with `canonical_entry(text, locale)` and typed with `parse_xlsx_cell_value(text, locale)` (`E/🔡️cell-value/🦀️.rs:89-104`). Results:
   - leading `'` → text; leading `=` → formula; `TRUE`/`FALSE` (and `WAHR`/`FALSCH` in German) → boolean;
   - otherwise `parse_xlsx_number` (`cell-value:45-53`): decimal separator from the locale, refused if the foreign separator appears or the separator appears more than once. Anything else is text.
5. The locale is the UI locale of the paste (`doc.ui_locale()`, `E/🦀️.rs:360`), not the locale of the source.

What is not parsed:

- Thousands separators (`1.234,50`, `1,234.50`), currency (`12,50 €`), percent (`50%`), dates and times (`23.12.2026`), scientific notation with locale signs. All become text. Excel's `text/plain` carries the displayed text, so currency, percent and date cells copied from Excel arrive as text.
- HTML tables: no `<table>`/`<tr>`/`<td>` parsing, so colspan, rowspan (merges), fonts, fills, borders, bold and number formats are not imported. Google Sheets puts its typed values in an HTML data attribute; that is not read.
- Style from text is never imported.

**Gap (High).** Build, in this order:

1. A locale-aware numeric reader in `E/🔡️cell-value/🦀️.rs` that takes the display forms above, reusing the number-format calendar and mask code in `B/🧬️schema/💡️inferences/🔢️number-format/` for dates and percent/currency detection (the same module the display side uses, so round trips match).
2. A `text/html` capture in `R/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts` (`getData("text/html")` next to `text/plain`), passed as a second argument, and an HTML table parser in `E/📋️clipboard/` that returns rows, spans and a small style subset. Map spans to the existing merge mutation (`B/🧬️schema/🧬️mutations/📐️set-sheet-layout/`).
3. Tests: a language-agnostic fixture (TSV and HTML from Excel, Sheets, LibreOffice), plus a check with one third-party parser on the same input, per the project rule.

## 5. Cut as move: are formulas that refer to moved cells re-pointed?

**Verdict: Present (the inventory was stale).**

- Cut is recorded in the packet (`E/📋️clipboard/🦀️.rs:645-657`, `packet["cut"] = true`). The move is planned on paste: `let moved = cut.map(...)` with `ReferenceTransform::MoveArea` (`:889`).
- Re-pointing: `xlsx_move_references` (`B/🧬️schema/🧬️mutations/🧮️recalculation/🦀️.rs:324-360`) rewrites every formula cell outside the moved block (`:336`), array formulas included (`:342-344`), and then `place_edits` (`B/🧬️schema/🧬️mutations/🧭️canonical-edit/reference-places.rs`) rewrites defined names, conditional formats, data validations, hyperlinks, table formulas, chart series and pivot sources.
- The move rule itself is `B/🧬️schema/🧮️calculation/📋️shared-formula/reference-transform.rs:127-160` (`MoveArea`), which also handles area removal when the target overlaps the source.
- Cells inside the moved block are skipped by the rewrite (`recalculation/🦀️.rs:333-335`) and written by the paste path, which is correct.

Not verified: cross-sheet cut at runtime, and drawings anchors (they are not moved by this path).

## 6. Opening and saving .xlsm, .xltx, .xlsb; vbaProject.bin, externalLinks, custom XML, slicers

**Verdict: Partial. .xlsm, .xltx and .xlsb are refused without a macro-specific message. Binary parts are preserved byte for byte. XML parts are re-serialised, not preserved byte for byte.**

Acceptance:

- Extension: the artifact declares only `.xlsx` (`X/📜️artifact-definition.json`, `representations[0].extensions`), and the MIME type `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`.
- Content: the sniff (`B/🚪️io/💾️binary/…/🦀️.rs` `sniff_xlsx_bytes`, deserializers `B/🚪️io/📥️import/🧩️deserializers/🦀️.rs:44-48`) accepts only the main part content type `…spreadsheetml.sheet.main+xml` (`B/🧬️schema/🗣️vocabulary/🦀️.rs:90-94`). A macro-enabled workbook (`…macroEnabled.main+xml`) or template (`…template.main+xml`) gives `Low` confidence (`…/🦀️.rs:185-186`), and the snapshot authority check refuses it (`B/🧬️schema/📸️snapshot/🦀️.rs:250`).
- .xlsb is binary (BIFF12), not OPC XML, and is refused by the same sniff.
- The source contains no `xlsm`, `xltx`, `xlsb`, `vbaProject`, `externalLink`, `customXml` or `slicer` handling (grep over `X`, excluding tests).
- User message: no macro- or unsupported-format message exists in the xlsx sources. The refusal reaches the user only through the framework's generic "no artifact opens this file" path, which was not traced to UI text. Treat as not verified.

Preservation on a file that is accepted:

- Split on import: `decode_xlsx` (`B/🚪️io/📥️import/🧩️deserializers/🦀️.rs:23-33`). Any part with `.xml`/`.vml` path or `+xml` type goes to `xml_parts` and is parsed. Everything else (for example `xl/vbaProject.bin`, images, printer settings) stays as `OpcPart.bytes`.
- Save: `encode_xlsx` (`B/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs` = `B/🚪️io/📤️export/🧵️serializers/🦀️.rs:12-31`) keeps binary parts byte for byte and re-serialises every XML part from its parsed model (`:23-30`). XML is therefore logically preserved, not byte-identical (attribute order, quoting and namespace prefixes can change).
- `calcChain` is dropped when stale (`:15-22`). This is a silent change and is not reported to the user.
- Content types: kept from `opc.content_types` (defaults and overrides), so `vbaProject.bin` keeps its type. Not verified at byte level.
- External links: `externalLinks/*.xml` are XML parts (logically kept). External references in formulas are not interpreted (no external-link resolution in the calc code, only hyperlink handling).
- Slicers: `xl/slicers/*.xml` and the `x14` extension inside worksheets are XML, so logically kept if the XML model round-trips unknown elements. Not verified.

**Gap (Medium-High, user-facing).** Build: (a) accept `.xlsm`, `.xltx`, `.xltm` and the macro-enabled content types at the sniff (`workbook_media_type_matches`, `B/🧬️schema/🗣️vocabulary/🦀️.rs:93`), keeping the main part type as read, and export the same type, not a fixed `main+xml`; (b) show a named notice when a file is refused and when a macro project is present but cannot run (the file opens, the project is kept, the notice says so); (c) report dropped calc chain and rewritten XML parts in the open dialog. Keep the macro project and external-link parts as byte-for-byte binary parts (move them into `OpcPart`, not `xml_parts`), so their bytes survive a round trip.

## 7. Progress and cancel: sort, fill, import, export, print/PDF, recalculation

**Verdict: Partial. Progress exists for most long jobs. Explicit cancel checks exist for PDF, find and CSV import only. The rest rely on framework cancellation between steps, which was not verified.**

| Job | Progress | Cancel in xlsx code | Where |
|---|---|---|---|
| Sort | Yes: `xlsx-sort`, tenths (`E/🗃️data/job.rs:433`), `reports_progress = sorts()` (`:459`) | No `is_cancelled` in `data/job.rs` | `E/🗃️data/job.rs` |
| Fill | Yes: `xlsx-fill`, chunked `Run::step` (`E/🖌️fill/job.rs:116`), `reports_progress` true (`:208`) | No `is_cancelled` in `fill/job.rs`. The doc says a cancel leaves the workbook as it was, because the whole gesture publishes once | `E/🖌️fill/job.rs` |
| CSV import | Yes: `delimited/🧵️work/🦀️.rs:74` | Yes: `cx.is_cancelled()` (`E/📑️delimited/🧵️work/🦀️.rs:252`) | `E/📑️delimited/` |
| CSV export | Not separately verified (shares the delimited surface) | Not verified | `E/📑️delimited/🎛️surface/🦀️.rs:32` |
| Print / PDF | Yes: `xlsx-pdf`, per page (`E/🗂️sheets/job.rs:524`) | Yes: `cx.is_cancelled()` (`:583`) | `E/🗂️sheets/job.rs` |
| Protect hashing | Yes: `xlsx-protect` (`:520`) | Via the same job, not separately checked | `E/🗂️sheets/job.rs` |
| Find, replace all | Yes: `xlsx-replace-all` (`E/🔎️find/job.rs:392`) | Yes: `session.cancel()` (`:251`) | `E/🔎️find/job.rs` |
| Recalculation | Retained calculation steps, `is_cancelled` checked in `workbook-formulas` (`B/🧬️schema/🧬️mutations/🧳️retained-calculation/`, `B/✏️editor/🧮️workbook-formulas/`) | Checked in the steps. No user-visible progress stage found | `B/🧬️schema/🧬️mutations/🧳️retained-calculation/` |

Also: `reports_progress` is false for the array-creation job (`X/…/array-command-job.rs:42`) and for the line, drawing, cell-format, rules and annotate jobs (`E/🎮️commands/lines.rs:134`, `E/🖼️drawings/job.rs:115`, `E/🎨️cell-format/work.rs:48`, `E/🚦️rules/job.rs:119`, `E/📌️annotate/job.rs:108`). Those are short single-step commands.

**Gap (Medium).** Add an explicit `cx.is_cancelled()` check between chunks in `E/🗃️data/job.rs` (sort, per run step) and in `E/🖌️fill/job.rs` (`Run::step`, before each chunk), with a test that a cancelled job leaves the workbook unchanged. Confirm, in the framework, that a cancel request reaches the job between steps (not verified here).

## 8. Charts: kinds read, drawn, authored; edit depth

**Verdict: Partial. Seven kinds are read, written and drawn. The editor exposes only kind, grouping, title, legend and data range. Axes, series colour and number format are stored but cannot be edited.**

- Kinds: `chart.rs` `KINDS` = column, bar, line, area, pie, doughnut, scatter (`B/🧬️schema/🧬️mutations/🖼️drawings/chart.rs:7`). `read_chart` (`:111`) reads any `*Chart` group; other chart types are kept with an empty `kind` and a `type_name` (`:28-30`) and shown as labelled frames. `write` (`:293`) and `plot_area` refuse kinds outside `KINDS` (`:249-251`).
- Drawn: the renderer draws the same seven kinds (`R/🧮️Interpreter/🧮️cell-grid/📈️chart/🟦️.ts:12`, branches at lines 57-181).
- Authored from the editor: `DrawingSession` (`E/🖼️drawings/session.rs:7-17`) has `kind`, `grouping`, `title`, `legend`, `range`, plus name and description. `definition` (`E/🖼️drawings/🦀️.rs:124-150`) builds the chart from these alone, and `series_of` re-reads series from the range.
- Stored in the model but not editable: `category_title`, `value_title`, `minimum`, `maximum`, `format_code`, `vary_colors`, and per-series `color`, `name_reference` (`chart.rs:33-57`). The renderer reads min and max (`B/…/figures.rs:124-133`), so the values are used when present.

**Gap (Medium).** Add fields to `DrawingSession` and to the chart dialog for axis min and max, axis titles, series colour (`ChartSeries.color`), and value number format, then write them through `definition` (`E/🖼️drawings/🦀️.rs:124`) and the chart mutation. Add a `chart.rs` round-trip test for each.

## 9. PDF: characters outside Windows-1252

**Verdict: Partial. Body text outside Windows-1252 is replaced with `?`. The document title is kept.**

- Body: `encode` (`E/🖨️print/fonts.rs:43-45`) maps each character with `byte` (`:33-41`). Characters outside the WinAnsi set become `?`. Font is Helvetica with `WinAnsiEncoding` (`E/🖨️print/pdf.rs:153`), no embedded font, so no fallback glyphs.
- Covered: Latin-1, the Windows-1252 specials (€, ‚, „, …, †, ‰, Š, Œ, Ž, ™ and others in `SPECIALS`, `fonts.rs:27`), and NBSP and thin spaces mapped to space.
- Not covered: Greek, Cyrillic, CJK, Arabic, Hebrew, emoji, and symbols such as ✓, ≤, ≥ and ≠. Each becomes `?`. German is fine.
- Title: UTF-16BE (`E/🖨️print/pdf.rs:35-37`), so Unicode titles survive in the document information.

**Gap (Medium, scope-dependent).** For non-WinAnsi scripts, embed a Unicode TrueType or CID font with a ToUnicode map in `E/🖨️print/pdf.rs` and a glyph source in `E/🖨️print/fonts.rs`. Until then, warn the user before export when `?` would be written, and list the characters.

## 10. Status bar: sum, average, count, min, max

**Verdict: Present. All five measures.**

- Query: `selection_summary::query` answers `sum`, `min`, `max`, `numbers` and `filled` (`E/🧮️selection-summary/🦀️.rs:99`). Only numeric cells (`t` absent or `n`) count as numbers (`:58`).
- Aggregation in bounded slices: `tableGridSummarizeV1` and `tableGridSummaryAddV1` (`R/🧮️cell-grid/📊️summary/🟦️.ts:11-25`), cancelled by `AbortSignal`.
- Display: average = sum ÷ numbers, count, min, max, sum, through a localized label (`R/🧮️cell-grid/🖼️view/🟦️.tsx:908-911`). Shown in `role="status"` `data-slot="table-summary"` (`:1226`).
- Note: text and formula-result cells with a non-numeric type are excluded from numbers, so a formula returning text is counted in `filled` but not in sum.

Gap: none for the five measures. Optional: show count of numbers next to the average.

## 11. Thumbnails and file previews

**Verdict: Absent. There is no artifact thumbnail mechanism in the framework. A query hook exists that could carry one.**

- Searched the whole `🧰️framework` tree (product `💻️os`, the renderer, the space, library and home directories, and the image, PDF and XLSX artifacts) for `thumbnail`, `artifactPreview`, `previewImage`, `preview_image`, `poster`, and `fn preview`. Matches are only in unrelated code (3D viewer, flow board, progress preview bytes, and a rejection string in `R/🧱️elements/🔌️PluginRuntime/🧺️handle-ui-intake/rejection.ts`).
- Artifact listing shows the artifact's icon (`icon_id`), not a preview.
- Existing interface that could carry a thumbnail: `ArtifactApp::document_query` (`🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:35`). It is an opt-in bounded query against the committed snapshot at its revision, and XLSX already implements it for selection summary and named ranges (`B/✏️editor/🦀️.rs:171-173`).

Build: add a `thumbnail` capability to `document_query` for XLSX (render the first page of the sheet with the existing page and PDF/SVG code in `E/🖨️print/`, output PNG or SVG bytes), key the cache by revision, and let the space or library listing request it through the same query lane. Add the same capability to the image and PDF artifacts. The listing UI itself was not located in the merged tree and must be found in the full repo before implementing.

## 12. Touch, mobile layout, focus order, roles, active descendant

**Verdict: Partial.**

- Roles present in `R/🖼️view/🟦️.tsx`: `grid` (`:1176`) with `aria-rowcount` and `aria-colcount` (`:1178-1180`), `aria-multiselectable="true"` (`:1181`), `row` (`:1071`, `:1194`), `rowheader` and `columnheader`, `gridcell` with `aria-colindex` and `aria-rowindex` (`:932`, `:982`, `:1092`), `aria-selected` (`:986`), `aria-colspan` and `aria-rowspan` for merges (`:983-984`), `status` with `aria-live="polite"` (`:1224-1226`).
- Focus order: roving tabindex. The grid root is `tabIndex={-1}` (`:1177`). The active cell is `tabIndex={0}`, all others `-1` (`:996`, and for headers `:711`). Tab therefore enters the grid at the active cell. There is no `aria-activedescendant` for the grid (the listbox in `R/🔽️choices/🟦️.tsx` does use it).
- Touch: `touch` is set from `pointerType === "touch"` (`:1115`). Handles use `touch-none` and larger hit areas when touch is on (`:806`, `:848`). Long press and double tap edit paths: `:784`.
- Mobile layout: no responsive classes or breakpoints in the cell grid (`sm:`, `md:`, `lg:` and `matchMedia` absent in `R/🧮️cell-grid`). Layout follows the window size only.

Gap (Medium for mobile). Add a compact layout (hidden formula bar on narrow widths, larger row height, toolbar collapsed into a menu) in `R/🧰️bar/🟦️.tsx` and `R/🖼️view/🟦️.tsx`. Add `aria-activedescendant` only if the grid moves to a composite pattern. Runtime screen-reader and focus-order checks remain not verified.

## 13. Threaded comments: read, show, author

**Verdict: Partial. Threads are read and shown read-only. Replies cannot be added, and resolve state is ignored. New notes have no author.**

- Read: `annotations` reads `threadedComment` parts through the sheet's relationships (`B/🧬️schema/🧬️mutations/📌️annotations/🦀️.rs:128-141`). Each comment's author comes from `persons` (`personId`). All comments on one cell are joined into one note, one line per comment as `author: text` (`:144-147`). Reply structure (`parentId`) is ignored, so the thread is flat. Resolve state (`done`) is not read.
- Show: `E/📌️annotate/view.rs:157-170` shows the author line and a "threaded" hint (`labels.threaded`). Shown only.
- Edit: `note-set` and `note-delete` on a threaded cell are refused with `THREADED` (`E/📌️annotate/🦀️.rs:184-186`).
- Author: a new legacy note takes its author from the existing note on the cell (`E/📌️annotate/🦀️.rs:192`). For a new note the author is empty. The current user's name is never written, so the note has no author.
- Not present: adding a reply, resolving, mention, editing another person's thread. Threaded comments are preserved on save (`B/🧬️schema/🧬️mutations/📐️line-edit/parts.rs:139`, shifted with rows and columns).

Gap (Medium). Build: stamp the note author with the current user's display name at `NOTE_SET` (pass the user identity through `XlsxHostContext`), then write `threadedComment` parts for replies (new part with `persons` entry) in `B/🧬️schema/🧬️mutations/📌️annotations/🦀️.rs`. Do not change the read path.

## 14. Strict and Transitional: diff of command registrations

**Verdict: Parity at the command level. The three editors register the same user-facing command modules. Differences are in dialect, default mode and conformance mutations, not in commands.**

Method: compared the builder chain of `E/🦀️.rs` (base registration at `:662-667`), `S/✏️editor/🦀️.rs:430-449` (strict) and `T/✏️editor/🦀️.rs` (transitional), and the kebab-case command ids in each subtree.

- Same command modules in base, strict and transitional: `annotations::view`, `cell_format`, `data_panels::data::view`, `data_panels::find::view`, `delimited::surface`, `drawing_panels::view`, `fill::job`, `rules::view`, `line_commands`, `sheet_panels::surface`, `workbook_commands`, plus `clipboard::install_interaction`, `sheet_panels::surface::install_dialogs`, `delimited::surface::install_dialogs`. Strict and transitional call `modes::edit::install` and the same `with_commands` chain (`S:443-445`, `T:` same lines).
- Differences found:
  - Dialect constant, document path and default mode id (`XLSX_STRICT_*` vs `XLSX_TRANSITIONAL_*`), in the header of each registrar.
  - Sheet interaction: base uses `worksheet_pin::windows::install_sheet_interaction` (`E/🦀️.rs:667`), strict and transitional use `worksheet_windows::install_sheet_interaction` with `NAVIGATOR_KIND_ID` (`S:449`, `T:447`). This is a wiring difference that should be checked for behaviour, not a missing command.
  - Command ids unique to strict or transitional are conformance and VML mutation ids (`set-conformance-attribute`, `insert-vml-part`, `set-main-namespace`, `set-relationship-base`, `set-worksheet-content-type`, `remove-vml-part` and their `-applied` forms). They are schema mutations, not editor commands, and they are not user-facing.
- Strict and transitional mutation sets differ only in those namespace names.

Gap: none found at command level. Behavioural parity (same results for the same action in both dialects) was not verified. Build: a parity test per command that runs one fixture in both dialects and compares the saved output after normalising the namespace.

---

## Ranked gaps by user impact (confirmed from source)

1. **Fill on a disjoint selection writes outside it** (item 3). Silent data change. `E/🖌️fill/job.rs:80-86`.
2. **Paste from Excel, Sheets or LibreOffice loses display formats and HTML structure** (item 4). Currency, percent and date values arrive as text; merges, bold and fills are lost. `E/🔡️cell-value/🦀️.rs:45-53`, `E/📋️clipboard/🦀️.rs:801-806`, `R/🛠️ShellHelpers/…/clipboard-activation/🟦️.ts:205-206`.
3. **.xlsm, .xltx and .xlsb refused without a named reason; kept XML is re-serialised and calcChain dropped without notice** (item 6). `B/🧬️schema/📸️snapshot/🦀️.rs:250`, `B/🚪️io/📤️export/🧵️serializers/🦀️.rs:23-30`.
4. **Stop-type validation not applied to paste and fill** (item 1). `E/📋️clipboard/🦀️.rs:599`, `E/🖌️fill/job.rs:118`. Subject to the Excel-parity decision.
5. **Mobile layout absent** (item 12). No breakpoints in the cell grid.
6. **Threaded comments read-only; new notes have no author** (item 13). `E/📌️annotate/🦀️.rs:192`.
7. **Conditional colour scale, data bar and icon set limited to presets** (item 2). `E/🚦️rules/model.rs:176-211`.
8. **Chart axis, series colour and number format not editable** (item 8). `E/🖼️drawings/session.rs:7-17`.
9. **Thumbnails absent** (item 11). Use `ArtifactApp::document_query`.
10. **PDF body text outside Windows-1252 printed as `?`** (item 9). `E/🖨️print/fonts.rs:43-45`.
11. **Progress without explicit cancel for sort and fill** (item 7). Framework behaviour to be confirmed.
12. **Accessibility not verified at runtime** (item 12). Roles present; focus order and screen reader not run.

Already known and still open from the inventory (not re-verified here): pivot tables, shapes, sparklines (absent); transposed and paste-special paste (absent); named-range reference validation view.

## Corrections to the inventory (`feature-inventory-1223.md`)

- Row 13 (multi-range): fill, clear and format were not "refused or unverified". Clear and format work across ranges. Fill silently uses the bounding box.
- Row 17 (external TSV and HTML paste): "output of `text/html` present in renderer" is wrong. Copy writes `text/plain` and PNG only (`R/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts` and `R/🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts:138-142`). No HTML is written or read.
- Row 18 (cut): "formula referrers not re-pointed" is wrong. They are re-pointed (item 5).
- Row 25 (validation): typing refusal is verified present (item 1).
- Row 26 (conditional formatting): colour scale, data bar and icon set are read, painted and authored from presets (item 2). The gap is authoring depth.
- Row 43 (status bar): sum, min and max are present, not only count and average (item 10).
- Row 46 (accessibility): ARIA is wider than listed: grid, row, gridcell, aria-selected, aria-multiselectable, row and column counts, aria-rowspan and aria-colspan (item 12).
- Row 27 (comments): threaded comments are read and shown. Author and reply are missing (item 13).
- Row 37 (PDF): correct as written.
- Row 45 (thumbnails): correct as absent. The interface to build on is `ArtifactApp::document_query`.

## Method and limits

- Source-level only. Nothing was compiled or run. The merged view omits staged parts that are not landed (integration-8 base split, xlsx-multi-user, speed, atomic-gesture, native-grid), so a few paths may differ in the full repo.
- Every verdict cites the file and line in the merged view. Most line numbers come from `grep -n` at the time of this audit. Entries marked `≈` or given as ranges in item 2 and item 3 are approximate and should be re-checked before editing.
- Not traced to end: keyboard routing of Ctrl+D and Ctrl+R to `fill::planned`; the generic "no artifact opens this file" message; the framework cancel path between job steps; the space and library listing UI (not in the merged tree).

## Second pass: `features-large`, key press to stored event, three editors (2026-12-23, read only; nothing compiled or run)

The base, Strict and Transitional editors route the same command ids to the same `handle`, grid view, table queries and paste hooks. The only difference found in `command_from_action` is the name of the unhandled-action fault.

| First browser run | In source now | Where |
|---|---|---|
| Formula bar entry | worked in the merged build | `browser-1223.md` |
| Broken formula message | fixed: the shell keeps the guest's fault code | `PluginRuntime/🚚️handle-turn-drive` |
| Paste of text | fixed: a bound paste chord reaches the browser's paste event | `ShellHost/🔎️command-bar/🎯️chord` |
| Insert row | fixed: chorded commands declare their arguments hidden; chords are `mod+plus`, `mod+-` | `🎮️commands/lines.rs` |
| Merge | fixed: the shell answers the table summary query; all three editors serve it | `draft-query.ts`, `document_query` |
| Typing past the last row | implemented, not run | cell grid |

Items above: 2, 3, 4, 6, 7, 8, 9, 13 and the compact layout of 12 are closed in source. Item 1: paste and fill do not check validation, as in Excel; no change.

Names: command and argument labels are built from an English and a German string, and palette commands take their accessible name from them. Commands outside the palette are stated by the grid, the formula bar, dialogs or programs. Fixed in this pass: the `Store Invalid Entry` command declared six arguments with raw identifiers as labels; they are now hidden.

Still missing:

| Severity | What |
|---|---|
| High (verification) | None of the fixes above has run in a browser, and the browser pane opens the Transitional editor only; Strict has no run at all |
| Medium | Item 11, thumbnails: no framework mechanism exists (large) |
| Medium | `insert-cell` value is not editable field by field in history (second landing) |
| Low | Accessible names of toolbar and dialog controls were not audited control by control; needs a screen-reader or accessibility-tree run |
| Low | A document replaced by a remote load or folder sync does not pass the typed-entries gate (see `browser-1223.md`) |

## Third pass: names, roles and keyboard paths (2026-12-23, `features-large`)

Law: `✏️editor/🧪️tests/♿️names/names.test.ts` (`bun test`), 13 pass. It reads every English and German name pair the editor declares, checks that each guest `button`, `input`, `select` and `toggle` is built with a name, checks every JSX control of the cell grid, and renders the picture question in both languages.

- Guest dialogs and panels are built by shared helpers that require a name; no unnamed control was found. Notices (growth, export, spill) are texts without controls.
- Grid: name box, formula bar, view tools, size fields, zoom, merge warning (`alertdialog`), resize separators, selection and fill handles, filter and list buttons all carry names; the only fix of this and the previous pass is the hidden `Store Invalid Entry` arguments.
- Keyboard: resize separators and the fill handle take focus and arrow keys; the selection handles are pointer and touch only (`tabIndex -1`), Shift with arrows is their keyboard path; escape closes view tools and the merge warning.
- Limit: guest dialogs are checked from their declarations, not rendered (no build); a screen-reader run is still open. The rule-order buttons are named "Move rule n up/down" ("Regel n nach oben/unten"); the arrow is an icon only.
