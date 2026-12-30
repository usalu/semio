# 📖️ PDF 1.7 editor: production feature matrix (2026-12-22)

Source reading only. Nothing was built, run or tested. Line numbers are from a shared worktree and may drift.
`C` = confirmed in code, `I` = inferred (host/framework behaviour not opened).

Paths are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/`.
`P` = `✏️editor/🖼️page`, `D` = `✏️editor/📄️document`, `NS` = `✏️editor/💾️native-save`.

Status: **S** supported, **P** partial, **M** missing, **H** in model/command only (no dedicated control).
"Command only" means the verb is declared on the app roster (`P/🪟️windows/🦀️.rs:95`) and is presumably reachable through the command palette or an agent with typed arguments (I).

## Scope of which editor

- 1.7 base (`✏️editor/🦀️.rs`) is the only one with incremental native Save (`:204`) and paged open (`:161`).
- 1.7 subset editors use `✏️editor/🧰️kit/🧾️pdf17/🦀️.rs`: non-paged open with empty password only (`:127-128`), full encode on save (`:123`).
- 1.4 editors use `🧾️pdf14`: page operations and `replace-page-text` (`:29`, `:168`), no inspector/text-layer/thumbnail roster; new document has zero pages (`PdfSnapshot::default()`).
- Hub registration: `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🦀️.rs` (C). Activation not verified.

## Matrix

| Feature | Status | Evidence / notes |
|---|---|---|
| Open | P | 16 MiB ceiling, larger files are refused: `🚪️io/📥️import/🔁️controlled/🦀️.rs:69,79` (C). Password retry envelope `🚪️io/📥️import/🦀️.rs:72` (C). |
| New | S | `✏️editor/🦀️.rs:251` blank Letter page (C). |
| Save incremental | P | Appends to the retained original (`NS/🧷️increment.rs`, route `NS/🧱️program.rs:152-159`). Any refusal (`Compact`, `:26`) silently falls back to a full write (`program.rs:180`) (C). |
| Save full rewrite | S | `🚪️io/📤️export/🧬️encode-and-reconcile/🦀️.rs:29,270,300` (C). |
| Undo / redo | P | Mutations have inverses, e.g. set-page-content restores the whole old page `…/✏️set-page-content/🦀️.rs:39-42` (C). UI/keys are framework-provided (I). |
| Edit text | P | Inspector field → `set-text` (`P/🖱️object-edits/🦀️.rs:35`), one show operator at a time, glyph-checked (C). Array kerning is flattened (`P/🧮️content-ops/🦀️.rs:43`). |
| Insert text | H | `insert-text` with numeric page/x/y (`P/🪟️windows/🦀️.rs:126`); no button or click-to-place: `authoring_controls` (`P/🔎️inspector/🦀️.rs:97`) offers annotations and page actions only (C). |
| Delete object | S | Inspector Delete button (`P/🪟️windows/🦀️.rs:338-343`); text advance preserved (`content-ops delete_text`) (C). No key binding declared in the PDF sources (C), framework default not checked. |
| Reflow / multi-line / paragraph edit | M | No layout engine; searched reflow, wrap, paragraph, layout (C for editor paths). |
| Page text replace (`set-page`) | P, destructive | `P/📝️page-text/🦀️.rs:6-25`: all text goes into the first run, every other run is emptied. Hidden from palette (`windows:119`), reachable by agent/API (C). |
| Fonts: change / size | P | Font by typed base name (`object-edits` `set_font_of_text`), standard 14 or already present (C). |
| Umlauts, € | S | Falls back to Helvetica/WinAnsi (`content-ops:26`) (C for path; glyph coverage I). |
| CJK, other non-WinAnsi | M for new text | Works only if a font already in the file covers it; else refused (`content-ops:26`) (C). |
| RTL / shaping / bidi | M | Searched bidi, RTL, shaping, harfbuzz in editor and font modules: none (C). |
| Font embedding from a user file | H/M | Only `set-font-reference` with an artifact id (`P/📄️document-edits/🦀️.rs:6`). No file picker. New standard-14 text is not embedded (I). |
| Image insert / replace | P | PNG only (`D/🖼️image-authoring/📂️picker-work.rs:61`). Replace has a button; insert is command only. JPEG/TIFF missing (C). |
| Image move / resize / delete | S (numeric) | Inspector fields (`P/🔎️inspector/🦀️.rs:20`). No image extract/export (C). |
| Vector graphics | P | Rectangle and line only, command only; existing paths move/resize/fill/stroke. No curves, ellipse, freehand drawing (ink is a fixed stroke) (C). |
| Drag to move/resize, handles | M | `canvasPointerMove`/`Up` emit nothing (`P/🎬️actions/🦀️.rs:232`) (C). Pointer down only selects. |
| Page add / delete / reorder | S | Inspector buttons (`windows:287`), thumbnail drag (`P/🔭️view/🖼️thumbnails/🦀️.rs:127`) (C). Single page at a time. |
| Rotate / crop / resize page | P | Typed numbers only; rotate 0/90/180/270 (`D/🦀️.rs:40`), boxes as text (C). No visual crop. |
| Merge / insert from PDF / replace | P | `merge-pick`, `replace-page-pick` buttons; 16 MiB (`P/✍️authoring/🦀️.rs:16,1050`); source decoded without password. Imports pages, their resources and form fields; outlines, destinations, labels, attachments of the source are not carried (C). |
| Extract | P | Button downloads new PDF; output keeps title/author info and language only (`authoring:909-912`): no outlines, labels, encryption (C). |
| Annotations | P | Note, highlight, underline, strike-out, squiggly, ink, link (`authoring:83`), placed at fixed top-left coordinates then edited numerically. Not anchored to selected text (C). |
| Forms fill | S | `fill_form_field` (`authoring:279`), inspector field on widget selection (C). No click-to-type on canvas. Signature fields not fillable (`authoring:~348`). |
| Forms create | H/P | `set-form-field` creates a hidden field with no widget (command description in `windows`) (C). |
| Digital signatures | M | No signing, validation or warning; searched sign, ByteRange, DocMDP in editor/export (C). |
| Outlines | H/P | Add bookmark field (`D/🦀️.rs:25`), top level by index. No outline panel or navigation (C). |
| Links | P | Create URL/page link. Not followable on canvas (pointer down only selects) (C). |
| Named destinations | P | set/remove (`D/🦀️.rs:192`) (C). |
| Metadata | S | Info fields, XMP as raw text, language (`P/🔎️inspector/🦀️.rs:229,150`) (C). Info and XMP not kept in sync (I). |
| Layers (OCG) | H | `set-optional-content` (`D/🦀️.rs:165`); canvas paint does not read optional content, no layer panel (C: no hit in `P/🗺️scene`). |
| Search | H | Logic and highlights exist (`P/🔭️view/🔍️search/🦀️.rs:41`); no find box, only actions `set-query`/`next-hit` (C: no control references them). No replace. |
| Select / copy | P | Object-level only; copy limited to text runs and solid unclipped rectangles (`P/📋️clipboard/🦀️.rs:103,141`). No character-range selection (C). |
| Zoom / navigation | H/P | Actions exist (`🔭️view/🎬️actions`), no buttons or page box found; thumbnails navigate. Wheel/pinch handled by host canvas (I). |
| Viewer (read-only app) | P/M | Text-summary list, not page rendering; no actions at all (`👁️viewer/🦀️.rs:22,108`) (C). |
| Encryption open | S | RC4/AES standard handler (`🔨️modules/🔐️encryption/🦀️.rs:582`) (C). |
| Encryption save | P, destructive | See risk 1. Command only, passwords are plain command arguments stored in the mutation (C). Permission bits not enforced by the editor (I: no check found). |
| Attachments | H | Text content typed as a string (`D/🦀️.rs:181`); no file picker, list download or open (C). |
| Redaction | M | Only the `Redact` annotation type round-trips; nothing applies it. Searched redact, sanitize, black-out (C). |
| Export / import formats | M beyond PDF | PDF and page extract only; no PNG/JPEG/text/HTML export, no print, no image→PDF found in editor (C for editor tree). |
| Keyboard access | P | Text layer buttons and inspector fields reach objects (`P/♿️text-layer/🦀️.rs:101`); canvas not keyboard-operable; no PDF-specific shortcuts (C). |
| Screen reader | P | Canvas name/description plus text layer for the current page; structure tree/alt text not used (`text-layer` header) (C). |
| Touch | P/I | Tap selects, thumbnail drag; no canvas drag. Pinch and target sizes not verified. |
| English + German | S | Labels, actions, faults bilingual (`P/🗣️labels`, `D/🚨️faults`). Inspector expects raw English ids (layout, mode, kinds) and `page:N` (C). Matches `Locale::{En,De}` only. |
| Multi-user / events | P | Event-sourced mutations, presence pointer/caret/selection. Content edits send whole page content; object ids are ordinals (`P/🧭️geometry/🦀️.rs:12,220`). See risk 5. |
| Unsupported content | S | `Unknown` operators preserved, page marked, edits of undisplayed objects refused (`P/🗺️scene/🦀️.rs:68-90`) (C). |
| Progress / cancel | P | Open, save, merge, extract are stepped jobs (C). Behaviour not run. |

## Silent loss / corruption risks

1. **Saving an opened encrypted PDF changes its passwords.** Open stores only the typed password as `user_password`, `owner_password: None` (`encryption/🦀️.rs:691`); save uses user as owner (`:704`). Opened with the user password (or empty): owner password is replaced by it. Opened with the owner password: the original user password stops working. (C)
2. **`set-page` empties all runs but the first** and skips the glyph check, so unencodable text is accepted and only fails at write (`🔨️modules/🖋️content/🦀️.rs:632`). `replace-page-text` (1.4) was not opened; check it for the same. (C for 1.7)
3. **Deleting an annotation shifts form-widget indices.** `object-edits:20` emits only `RemoveAnnotation`; fields address widgets as `[page, index]` (`🔨️modules/⬆️lower/📚️catalog-and-info/🦀️.rs:236`); no retarget in diff or mutation. Fields can attach to the wrong annotation or lose the widget. (C)
4. **Page insert/delete/move does not retarget** page labels, open action, or link *actions* (GoTo); only link destinations, outlines, named destinations, widgets (`authoring:561-610`). (C)
5. **Concurrent editing.** `SetPageContent` replaces the whole page program and addresses pages by index; only `set-page` carries a revision. A second writer's edit on the same page can be overwritten; undo restores the whole older page; ordinal object ids can retarget a selection. Framework rebase/draft-staleness handling not opened (I).
6. **Deleted content stays in the file** after incremental save (appended section, original bytes retained). Users deleting sensitive text will believe it is gone. (C for design)
7. **Signed PDFs**: a fallback full write invalidates signatures without notice. (C: no signature check)
8. **Passwords travel in mutations/snapshot**, so likely into event history and to collaborators (I for distribution).

## Top 10 gaps, by user impact versus effort

| # | Gap | Effort | Files to change |
|---|---|---|---|
| 1 | Password rewrite on save (risk 1): retain the original security dictionary/keys, or refuse and ask | S-M | `🔨️modules/🔐️encryption`, `🚪️io/📥️import` (+`🔁️controlled`), `🧬️schema/📸️snapshot` encryption type, `NS/🔐️sealed-writer.rs`, `🚪️io/📤️export` |
| 2 | `set-page` collapses page text (risk 2): per-run edit or refuse multi-run pages, check glyphs | S | `P/📝️page-text`, `✏️editor/🧰️kit/🧾️pdf14` |
| 3 | Widget and page-reference retargeting (risks 3, 4) | S | `P/🖱️object-edits`, `P/✍️authoring` (`retarget_*`) |
| 4 | Visible find, zoom, page-number controls | S | `P/🪟️windows`, `P/🔭️view`, `P/🔎️inspector`; viewer later |
| 5 | Insert text/shape/image buttons with click-to-place; keyboard shortcuts (Delete button already exists) | M | `P/🎬️actions`, `P/🔎️inspector`, `P/🪟️windows`, `✏️editor/🎭️modes/✏️edit` |
| 6 | Drag move/resize and in-place text editing on canvas | M-L | `P/🎬️actions` (pointer move/up), `P/🗺️scene`, `P/🧭️geometry` |
| 7 | Honest removal: "sanitize/rewrite" save, true redaction, signed-file warning | M-L | `NS/🧱️program.rs`, `NS/🧾️job.rs`, `P/🖱️object-edits`, `D/🚨️faults` |
| 8 | Concurrency-safe edits: operator-level mutations with base revision and stable ids | L | `🧬️schema/🧬️mutations`, `🔺️diff`, `P/🧭️geometry`, `P/🎬️actions` |
| 9 | Unicode fonts: embed a Type0 fallback, font upload, CJK then RTL shaping | L | `P/🧮️content-ops` (`ensure_font`), `🔨️modules/🔤️fonts`, `⬆️lower`, `D/🖼️image-authoring` picker pattern |
| 10 | Large files (>16 MiB) for open and merge | M-L (limit reason not investigated) | `🚪️io/📥️import/🔁️controlled`, `P/✍️authoring` (`MAX_SOURCE_BYTES`) |

Next after these: read-only viewer that renders pages; extract/merge carrying outlines and labels; attachment picker/download; JPEG images; export to image/text.
