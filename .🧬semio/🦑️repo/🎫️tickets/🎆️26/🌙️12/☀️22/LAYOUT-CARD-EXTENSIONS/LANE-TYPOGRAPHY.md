# 🔤️ Lane `typography`, 24 December 2026

`A` = `…/🪆️subsets/✳️any`, `E` = `A/✏️editor`, `ENG` = `E/⚙️engine`, `P` = `ENG/🎬️scene/📄️paragraph`.

**No Rust is compiled or run.** No TypeScript typecheck. The TypeScript tests below passed.

## 1. Preflight sees the wrapped layout (written)
- New `ENG/🚩️text-fit`: `text_fit(snapshot)` lays out every thread end through `begin_addressed_frame` and `overset_bounds`, in 40 ms slices, and keeps the answer until pages, stories or styles change. It drives funded turns with its own `StepContext`.
- `E/📌️panels/🚦️preflight`: the 400-byte guess is gone. `text.overset` comes from the layout; `text.checking` (info, asks for a repaint) and `text.unchecked` (warning) are new, English and German.
- Text of a frame without its story is laid out as a plain frame, so one missing story does not stop the check.
- Registered the text lane's checks (synthesis, wrap, overset, text-edit) and the new ones in `inventory.test.ts` and `📦️packages/🟦️typescript/📋️project.json`.

## 2. Page numbers (written)
- No schema change: U+E000 is the page number, U+E001 the number of pages (`paragraph::PAGE_NUMBER`, `PAGE_COUNT`).
- The shared layout shapes the resolved digits and maps clusters back to story bytes. A parent frame shows each page its own number. A story threaded across pages is laid out a second time when a number lands on another page than the first frame's.
- The text field shows `⟨#⟩` and `⟨##⟩`; deleting part of a token removes all of it.
- Commands `insertPageNumber`, `insertPageCount` (appended rows): palette, context menu of one selected text frame, undo as one `edit-story`. Without an edited story they append to the selected text frame.

## 3 and 4. Paragraph fields and vertical alignment (written)
- `ParagraphStyle`: `spaceBefore`, `spaceAfter`, `firstLineIndent`, `leftIndent`, `rightIndent`, `listKind` (`bullet`|`number`), `listMarker` (at most 32 bytes). `Frame::Text` and `update-text-frame`: `verticalAlign` (`top`|`center`|`bottom`). All optional and omitted when unset; no binary tag or protocol change.
- Carried through model, validation (cold, retained, TypeScript), patches, cold and retained apply/undo/output and their TypeScript twins, SQLite (7 columns on `layout_paragraph_style`, 1 on `layout_frame_text`), text grammars, GraphQL, proto, JSON schemas.
- Framework: `FontParagraphCursor::set_indents` / `FontParagraphJob.setIndents` set each hard paragraph in its own box (Rust and TypeScript).
- Layout: indents and spacing per paragraph; list markers are drawn (not part of the story), numbers count over consecutive numbered paragraphs, the marker text is the bullet, or what follows the number. A centred or bottom frame moves its glyphs column by column; a column that text wraps around stays at the top.
- Inspector: the paragraph fields on each paragraph style; vertical alignment on a selected text frame (not on parent page overrides).
- IDML both ways: spacing, indents, bullets, numbering, `VerticalJustification`, `<?ACE 18?>` for the page number, a `Last Page Number` text variable instance for the count.
- Enter continues a list by itself. Backspace at the start of a listed paragraph gives it a plain copy of its style. Not for the first paragraph of a story (the field sends no edit there) nor for an empty last item (Backspace removes the line).

## Not done
- 5, hyphenation: left out, the repository holds no hyphenation pattern set.

## TypeScript run here (`repo --language=en test-file`)
| File | Result |
|---|---|
| `ENG/🚩️text-fit/🧪️tests/🟦️.ts` | 1 pass |
| `P/🧪️tests/#️⃣page-fields/🟦️.ts` | 1 pass |
| `ENG/🔤️text-edit/🧪️tests/🟦️.ts` | 6 pass |
| `P/🧪️tests/🟦️.ts` | 2 pass |
| `P/🧪️tests/🖋️synthesis/🟦️.ts`, `ENG/🖼️render-work/🧪️tests/🚩️overset/🟦️.ts` | 1 pass each |

| framework `📄️paragraph/🧪️tests/🟦️.ts` | 3 pass |
| `P/🧪️tests/🔘️lists/🟦️.ts` | 1 pass |
| `🧪️tests/🔬️typescript-package-commands/behavior.test.ts` (IDML, diff algebra) | 46 pass |
| schema `🏗️structure` 2, `✅️validation` 1, `🧳️retained` 18, `🔣️transport` 3, `original-pack` 1, SQLite `card` 1 | pass |

Schema test files without a `test` block ran only through `behavior.test.ts`, or not at all.

## Rust to run
| Crate | Tests |
|---|---|
| `semio-s-artifact-layout-layout-engine` | `the_check_answers_again_when_the_document_changes`, `a_frame_without_its_story_does_not_stop_the_check`, `a_parent_frame_shows_each_page_its_own_number`, `a_page_number_carried_to_the_next_page_of_a_thread_counts_that_page`, `page_fields_are_tokens_in_the_field_and_characters_in_the_story`, `canvas_and_export_break_lines_and_place_glyphs_identically` |
| `…-layout-engine-scene-tests`, `…-flow-tests` | existing (paragraph gained fields) |
| `…-layout-editor-panels` | `preflight_reports_text_that_has_no_room_in_its_frames`, `preflight_reports_all_expected_issue_codes`, `preflight_stays_linear_in_the_document_size` |
| framework `semio-framework-2d-text-font-run` | paragraph tests |
| schema crates | diff, mutation, round-trip, `update-paragraph-style`, `update-text-frame` tests |
| `…-layout-engine` | also `listed_paragraphs_are_drawn_behind_their_markers`, `vertical_alignment_shares_out_the_room_below_the_text`, `backspace_at_the_start_of_a_listed_paragraph_takes_it_out_of_the_list` |
| `…-layout-editor` | command and context-menu cases (two new commands) |
| examples | `every_authored_example_is_canonical_valid_clean_and_as_described` (an example whose text does not fit now fails) |

## Open
- `text_fit` runs again after every page, story or style edit; not measured on large documents.
- The export job writes no preflight manifest (`preflight_json: None`), so only the panel and the canvas mark warn.
- The browser field's own right-click menu has no insert entries. Find-and-replace and IDML carry the reserved characters as they are (IDML has no InDesign page marker yet).
