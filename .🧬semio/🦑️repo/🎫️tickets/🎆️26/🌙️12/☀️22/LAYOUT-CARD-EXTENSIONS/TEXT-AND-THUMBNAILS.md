# 📄️ Text on the canvas and thumbnails

## Status
Code written. No Rust code of this lane has been compiled or tested. Queued builds are cancelled; a central build follows.
Check attempts failed outside this lane: first a missing manifest under stdio `drawing/🕸️graph`, then the export engine package manifest failed to load.

## Audit claims
- a (canvas lays text out with Anta / 0.6 width): false for the mounted app. Both windows and the viewer render through `LayoutRenderWork`, which calls the same `begin_addressed_frame` as the export. Anta is only in the unmounted `render` path (`canvas_layers`, `preview_layers`), which the host refuses for canvas bodies.
- b (text vanishes below zoom 0.35): true; now one box per real line.
- c (stored original without preview): picker imports make such links. The canvas has no read access to originals, so the picture cannot be shown without a framework change. Only the false "missing" styling is removed.
- d (linear story and link search per frame): true; indexed once per assembled list.
- e: handed to the canvas interaction lane, not edited.
- f, g: catalogue rows and page rows now show pictures.

## Unmounted `render` path
Can be deleted. Not done: editor and viewer trait `render` and about 30 tests still reference it, partly in the canvas interaction lane. Nothing in io, hub or thumbnails calls it. New painting belongs in `LayoutRenderWork`.

## Text editing interface
`LayoutParagraphState::glyph_place(doc, row) -> LayoutGlyphPlace { line, left, baseline, advance, size, range, rotation, center }` after `begin_addressed_frame` and `advance_one_funded`.

## Done (not compiled)
- `ENG/🎬️scene`: per-list story and link index; line boxes below zoom 0.35 (`📄️paragraph`, `bars` argument on `begin_addressed_frame`); `glyph_place`; `🔎️thumbnails/`; `🧪️tests/⚡️canvas/`.
- Catalogue and document panel rows use the pictures.
- Outside the lane: one argument in `🖼️render-work/🦀️.rs` (approved) and new assertions in its test; `false` argument in the export paragraph wrapper; `L/Cargo.toml` gained `semio-framework-ui-row-thumbnail` (import lane file). `Cargo.lock` is not refreshed.

## Open
- Caret positions for empty lines, spaces at line ends and after the last character (`glyph_place` covers published glyphs only).
- List and port of the tests that use `canvas_layers` (not started). Do not delete `canvas_layers` yet.
- Hand-over of `📄️paragraph`, `🧵️flow`, `🧵️text-engine` waits for a passing build.

## Tests that matter
- Run: page miniature against librsvg, 1 pass, 0 fail; preview view law, 1 pass, 0 fail (1 filtered out).
- Not run: `canvas_and_export_break_lines_and_place_glyphs_identically`, `one_assembled_list_indexes_each_story_once`, `a_stored_original_without_a_preview_is_not_painted_as_missing`, `🔎️thumbnails` laws (3), render-work `preview_prepares_flow_only_when_a_story_is_visible`, `page_rows_show_a_miniature_of_their_page`, `every_frame_and_card_row_shows_a_drawing_of_a_sample`.
- No failing run was observed before the fixes.
