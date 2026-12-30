# Speed and robustness of the PDF 1.7 editor (WAVE-3/speed)

**This set is final: three patches.** No cargo job of this lane is queued any more. None of its Rust was ever compiled.

## Stacking

Order: `recovery/2..5`, then `speed/1`, `speed/2`, `speed/3`. Checked with `stack-patches.py`: all apply without fuzz.

- `speed/1` and `speed/3` are now generated **against the recovery 2-5 stack** and no longer apply to the bare live tree. `speed/2` applies to both.
- `speed/1` meets recovery 3 and 4 in `Canvas2dHost/🟦️.tsx`: only `textEdit` becomes a `useMemo`; `useViewMemory` and `usePresentation` stay.
- `speed/3` meets recovery 2-5 in `🪟️windows/🦀️.rs`: the retained document moves from `PaintedCanvas` to `PagedCanvasMemo`; the `view_memory_layer` and `presentation_layer` pushes stay.
- With all wave-3 sets (recovery, photos, speed, signatures, content) the three speed patches apply. `recovery/1`, `recovery/7`, `content/1` and `content/2` failed in my dry run with and without the speed set.

## The audit, item by item

| Item | Verdict |
|---|---|
| 1 `from_utf8(..).expect` on XObject/SMask names | **Dropped as described.** Names reach these as lexer `String`s (`/#FF` decodes to U+00FF), copied whole. **A different panic is real by reading:** an image typed by the reference builder under a name over 128 bytes, later named as an SMask, overflows `name[..id.len()]`. Fixed in `speed/2`. Panic never executed. |
| 1 lexer/pdf-header, jpx:196/231 | **Dropped.** Header bytes are digits and periods only; the jpx tile is bounds-checked and set before the `unwrap`. |
| 2 graft `unwrap_or_default` | **Dropped.** `bind_resources` refuses the write when the entry is unreadable; the law `a_write_that_would_replace_an_unreadable_resource_entry_is_refused` exists. |
| 3 `renderFrame` rebuilds scene JSON, reads computed styles | **Dropped as described** (cached string, identity compare; computed style only during a gumball gesture). **Confirmed:** a panning frame walked every layer. Fixed in `speed/1` (derived data per parsed scene, paint-order bounding tree). |
| 4 originals unbounded in bytes | **Confirmed**, fixed in `speed/1`: 256 MiB budget shared equally, `createImageBitmap` at display size in halvings, bitmaps closed, re-read on zoom-in. |
| 5 paint cache deep compare | **Partly confirmed by reading, not measured, not changed.** The object walk is O(objects) per sync; stream bytes compare by pointer when shared (import shares them), byte by byte when owned. A revision is not available on the press path. |
| 5 `Bounded::insert` drops new entries | **Dropped:** intended for a working set over the budget; LRU would miss every time. |
| 5 `page_text`, `PageSheet::of`, `page_spans` | Linear by reading (page size, page count); not measured, not changed. |
| 5 whole-document clone | **Confirmed** for the paged canvas below the retention size; fixed in `speed/3`. **No measurement yet, so no speedup claimed.** |
| 6 "Empty canvas" English only | **Confirmed**, fixed in `speed/1` (`ui.host.emptyCanvas`, en and de). |

## Measurements (TypeScript)

One panned frame, 8 layers on screen, `✂️layer-culling` law, vitest/jsdom on this Mac:

| Off-screen layers | reads before | reads after | ms before | ms after |
|---|---|---|---|---|
| 100 | 1170 | 202 | 0.110 | 0.070 |
| 10 000 | 90 270 | 202 | 3.30 | 0.046 |
| 100 000 | 900 270 | 202 | 32.6 | 0.026 |

The first paint of a new scene still walks every layer once (it builds the tree); its cost was not measured. Originals have a bytes law (`🖼️original-cap`), no timing.

## Tests

- Before, on the bare live copy: 21 files, 235 tests passed, 3 unhandled `handleDrag*/handleDrop is not a function` errors.
- After, on the recovery 2-5 plus speed stack: 21 files, 241 passed, the same 3 errors. The recovery set's own new test folders were not in this filter.
- `translation-totality`: 2 passed (before the rebase).
- Hostile-name fixtures open in pdf.js (`open-hostile-name-fixtures.mjs`).
- `tsc` over the touched files showed errors only on lines this set does not change (context menu, `handleDrag*`); run before the rebase.

`repo test-file` could not run in the copy (no sealed snapshot, capacity wait), so vitest ran directly with the package's own config.

## For the integration compile (what is unproven)

- testkit: `hostile_resource_names_lift_like_the_reference_lifter`.
- page-editor-tests: the existing paged canvas laws cover `speed/3`; `interaction_cost_by_document_size -- --nocapture` prints `warmPaintUs`, `pressUs`, `pageTextUs`, `sheetUs`, `pageRequestUs`, `documentCloneUs` for 10 to 1000 pages. It asserts nothing. `documentCloneUs` is what `speed/3` removes from a small page request; `pressUs` with `shared=false` against `shared=true` answers item 5.
- Not run: any browser. `createImageBitmap` resizing is only stubbed.
