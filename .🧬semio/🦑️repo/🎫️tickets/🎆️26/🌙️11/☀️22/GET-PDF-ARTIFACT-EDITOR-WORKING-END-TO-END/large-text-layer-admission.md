# Large document text layer admission

## Cause

`pdf.text-layer.child` is emitted by `render_text_layer` (`PDF 1.7 base editor page/text-layer/🦀️.rs`) when `column.try_child(..)` is refused. A UI tree admits at most `UI_DOCUMENT_NODES` = 128 nodes in total, of which `TREE_WINDOW_BODY_NODE_BUDGET` = 103 belong to a window body (`🧰️framework/.../ui/contract/budget`). The text layer listed one row per document fact, per page heading and per page object of the WHOLE document. The 65-page bachelor thesis has far more than 103 rows, so admission refused the child, the body build failed in the original turn, and the document never bound.

The thumbnail strip had the same defect (one row plus up to two move rows per page, so about 33 pages fit), and would have refused the thesis next.

## Fix (bounded per-current-page windows)

- Text layer: lists the three document facts, the heading of the current page (view page, clamped) and that page's objects. If the page holds more objects than the budget, the list is cut and ends with a localized "Not listed: N more objects on this page" row. It can no longer exceed the budget. `text_layer_lines` and `render_text_layer` take the current page.
- Thumbnails: `thumbnail_window(count, current)` yields a run of pages centred on the current page sized by the node budget (3 nodes per page); `render_thumbnail_strip(_marked)` take the current page. Changing the page moves the window.
- `render_page_body_peers` passes the transient view page to both bodies.

## Tests (native)

In `pdf17-registered-edit-tests` (`✏️editor/🧪️tests/🔬️unit/📝️registered-edit/🦀️.rs`):
- `text_layer_lists_the_current_page_of_a_real_document_with_localized_labels` (rewritten for per-page listing).
- `text_layer_and_thumbnails_of_the_thesis_stay_within_the_window_budget_on_every_page` (the committed thesis, first/middle/last/out-of-range page, both locales, text layer and strip admit).
- `thumbnail_window_is_a_bounded_run_around_the_current_page`.

## Rebuild needed

The PDF wasm (all PDF editor plugins that include the shared page editor: 1.7 family and 1.4 canvas editor) must be rebuilt; then run `repo tools exec --light bun -- T/run-suite.ts sweep-document.ts large-en`.

## Not done

Objects beyond the cut on one very dense page are not reachable through the text layer (only reported); a follow-up could page them by an offset in the view state.

## Verification status (2026-11-30, native)

`repo cargo ... test -p ...pdf17-registered-edit-tests -p ...page-editor-tests -- text_layer thumbnail --test-threads=1` (SEMIO_SOURCE_SNAPSHOT_MODE=off): page-editor-tests 3 passed, registered-edit-tests 3 passed (including `text_layer_and_thumbnails_of_the_thesis_stay_within_the_window_budget_on_every_page`).

## Root cause of the `pdf.thumbnails.args` failure

Not the window size. The worst-case node cost of the strip is 2 (tree root + section) + 3 per page (row + earlier + later move rows), so `(TREE_WINDOW_BODY_NODE_BUDGET - 2) / 3` = 33 pages is exact (item and collection budgets are far above that: about 10 value items and 5 map collections per page against 3328 items / 640 collections). The strip window needs no further shrinking; the text layer is a separate window body with its own ledger (it shares nothing with the strip).

The failing test only `drop`ped each rendered strip. A dropped built tree hands its UI-value collections back for incremental retirement; the test then rendered the next page/locale into the same one-page fixture arena, which was still holding the previous tree's maps, so the first `UiMapBuilder::try_new` in `numbers()` (`pdf.thumbnails.args`) was refused. The test now retires every strip with `observe_and_retire_fixture_tree` like the text layer already did, and names page and locale in the failure message.

## "descendants remain borrowed"

Secondary effect: it fires from `UiArenaFixture` closure while unretired handbacks (the dropped trees, plus the partial builders of the refused render) were still pending after the panic unwound. It disappears once the test retires its trees. No framework change made: I found no evidence of a leak on the refused-admission path itself (partial builders hand back through `Drop`); a dedicated framework test for that path was not added and remains an open follow-up.
