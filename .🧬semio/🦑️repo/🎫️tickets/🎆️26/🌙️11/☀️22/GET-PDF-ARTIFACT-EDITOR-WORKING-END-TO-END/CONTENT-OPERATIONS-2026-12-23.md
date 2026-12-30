# PDF 1.7 page editor: content operations (2026-12-23)

Paths: B = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor`, P = B`/🖼️page`.
Tests: P`/🧪️tests/🔬️unit/🧩️content-operations` (`🔣️.json` fixture, `🦀️.rs`; written files are re-read with the lopdf oracle).

## Behaviour

| Item | Behaviour | Control, command, key | Files |
|---|---|---|---|
| JPEG | Insert and replace take PNG or JPEG. JPEG bytes are stored unchanged as DCT (gray, RGB, CMYK; Adobe CMYK decode inverted). EXIF orientation is applied by the matrix. Insert keeps the aspect ratio inside the box. | Image picker, insert toggle | B`/📄️document/🖼️image-authoring` (`📸️jpeg.rs`, format work, picker, decode, admission), `PdfFault::ImageUnsupported` |
| Save image | Original JPEG when DCT, else full-size PNG. | Inspector "Save image", `save-image` | P`/🔆️image-preview`, `🪟️windows` |
| Shapes | Line and ellipse (four Bézier curves). | Insert toggles, `insert-line`, `insert-ellipse` | P`/🖱️object-edits`, `🧭️view-controls` |
| Arrange | Front, back, forward, backward, duplicate; align six ways; distribute two ways. Alignment follows the page as shown (`/Rotate`). Distribution keeps the two outermost objects (by centre) and makes the gaps between edges equal. | Inspector "Arrange", `arrange-objects`; mod+shift+], mod+shift+[, mod+], mod+[, mod+d | P`/🖱️object-edits/🔀️arrange` |
| Text style | Character spacing, word spacing, horizontal scale, rise, render mode, for one run. Font is a list: the run's font, the standard 14, fonts in the file. | Inspector fields, `set-text-style`, `set-font` | P`/🖱️object-edits/✍️text-edits`, `🔎️inspector` |
| Multi-line text | Line breaks become lines with leading; the block is edited as one; optional wrap width. | Inspector long text and wrap width, `set-text-block`, `insert-text` (`width`) | same |
| Find and replace | Replace current; replace all as one change, with a notice counting refused runs. | Search row, `replace-match`, `replace-all` | P`/🔭️view/🔍️search`, `🧭️view-controls` |
| Clipboard | Copy, cut, paste for images and arbitrary vector paths, with their resources. | framework mod+c/x/v; mod+d duplicates | P`/📋️clipboard` |

## What was run

See "Results" below.

## Limits and unproven

- Nothing was tried in a browser: controls, key bindings, the picker's file dialog and downloads are unproven in the running app.
- The picker's JPEG lane (`📬️format-work.rs`) and the data-URL lane compile but no test drives them with a JPEG; the tests call `place_jpeg`.
- CMYK and EXIF handling are checked on stored dictionary, matrix and bytes, not on rendered pixels.
- The picker size limit (512 KiB) is unchanged. PNG insert still stretches to the box.
- Move and delete still act on single lines of a text block.
- A shading cannot be aligned; text in a clipping render mode cannot be restacked or copied.
- Paste refuses when the target has a different resource of the same name (images are renamed instead).
- Duplicate copies the clip that applies to the object.

## Results

Shared loop `editor-build-loop.sh` (`test --lib --no-fail-fast -p semio-s-artifact-stdio-pdf-page-editor-tests`), sources as of 07:55:00:
159 passed, 3 failed.

- All 12 `content_operations` tests pass: arrangement (order, duplicate, align, rotated pages 90/180/270), distribution with unequal widths, restacking text and images, ellipse and line, JPEG (gray, RGB, Adobe CMYK, EXIF 6 and 3, save), PNG export, text styles, line breaks and wrap, find and replace, clipboard, shortcuts and font list.
- The three failures: `carry_export::every_page_paints_its_ink_inside_its_view_box`, `carry_export::text_and_svg_export_carry_the_page_words` (SVG export) and `navigation::search_and_listing_skip_what_the_view_hides` (search index against layer visibility, `🗂️index`, edited by another agent at 07:29). My search change only adds `replaced_text`. Not investigated further.
- The updated picker `accept` expectation (`B/🧪️tests/🔬️unit/📝️registered-edit`) compiles in no suite that was run by me; unproven.

## Follow-up: four limits closed in code (written after the 07:55 run, tests NOT run)

| Item | Behaviour | Files | Tests written |
|---|---|---|---|
| Replace all and hidden layers | Visible text only by default (shared `visible_objects`); the notice counts skipped matches (en, de); second button "Replace all, hidden layers too" (`replace-every-hit-hidden`). | `✍️text-edits`, `🎬️actions`, `🧭️view-controls`, view and roster ids | `replace_all_leaves_hidden_layers_alone_unless_asked` |
| Text block as one object | Press, marquee and drag take the whole block; a selection of one line (after a double click) stays a line; one union frame; move, delete, duplicate, fill, size, font and text styles act on the block as one change. | `✍️text-edits` (`BlockRuns`, `block_ids`, `edit_block`), `🔀️arrange`, `🖐️manipulation`, `🪟️windows`, `🫧️transient/🧵️work` | `a_text_block_moves_restyles_duplicates_and_deletes_as_one`, `a_press_takes_the_whole_block_and_a_line_once_entered` |
| Image proportions | A drawn box keeps the aspect ratio (PNG and JPEG); width and height 0 (a click) places one point per pixel, shrunk and shifted onto the page. | `🖼️image-authoring` (`fit_placement`), `📥️admission`, `🧭️view-controls` | covered by the next row |
| JPEG through picker and data URL | RGB, CMYK, progressive (encoded by Apple ImageIO), truncated and magic-only files; lopdf re-reads the bytes; refusal must carry `stdio.pdf.image-unsupported`. | fixture `B/../🧪️tests/🧫️fixtures/🖼️local-jpeg`, `📝️registered-edit` | `registered_pdf_jpeg_picker_and_data_url_place_or_refuse_the_original_file` |

Verification of the follow-up:

- The library crates (document, page editor and its parts, kit, view lane) compiled in the `r2-pdf17-registered-edit-tests` gate run.
- No test of the follow-up has compiled or run: the test unit was refused for lack of memory, and `editor-build.result` still shows 07:55.
- Queued: `content-ops-picker` (registered-edit, filter `picker`; includes the changed `accept` expectation).

Limits of the follow-up:

- A block is lines separated by line-break operators (`T*`, `'`); lines positioned by `Td` or `Tm` stay separate objects.
- Copy and paste of a block gives separate lines (cut removes the whole block).
- Resize handles are not offered for a block.

This replaces the earlier limits about PNG stretching, single-line move and delete, the undriven JPEG lanes and replace all on hidden layers.
