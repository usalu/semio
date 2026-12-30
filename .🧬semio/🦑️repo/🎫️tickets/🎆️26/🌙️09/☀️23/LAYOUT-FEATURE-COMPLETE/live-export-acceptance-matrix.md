# Live Layout export acceptance matrix

Run against the next live build, after the frozen Pages proof is accepted. The frozen Blank proof uses a 595 × 842 pt page and checks one PNG density and a sampled PDF. Its output cannot stand in for the live fractional ISO A4, compensated bleed, Original-first, or Unicode archive cases.

| Feature | Mounted Rust checks | Independent reader and browser status |
| --- | --- | --- |
| PNG density and dimensions | Export `pages` target, `each_export_preserves_the_physical_page_size` checks 72 × 36 pt at 300 dpi, 300 × 150 pixels, pHYs 11811 on both axes with meter unit. `chosen_pages_download_as_one_archive_with_readable_names` checks 72/144 dpi per member. `print_resolutions_download_as_compressed_png` checks A4 2481 × 3508 at 300 and 4961 × 7016 at 600 plus compression. | The mounted print test now asserts exact square-pixel pHYs values of 11811 and 23622 pixels per metre. Run `physical-size-oracle.mjs <fixture-folder> --print` with the printed files and `law.json`. Sharp accepted both independently encoded references in `20261227T133440643Z-28742-s138mw` and refused a 600 dpi-sized PNG tagged as 300 dpi in `20261227T133440643Z-28741-nmfx3z`. The updated mounted test awaits a native run. The direct-raster Ajv/Sharp probe is source/model evidence. No live A4 browser DPI selector journey is currently mounted. |
| PDF trim, bleed and public choice | Export `pages`, `blank_a4_exports_at_the_iso_physical_size`, `fractional_page_trim_preserves_dimensions_and_clips_raster_paint`, `bleed::pdf_bleed_extends_every_page_and_wraps_the_actual_paint_stream`, and `bleed::negative_and_nonfinite_bleed_is_refused`. Editor companion `command_from_action_bridges_optional_pdf_bleed` covers omitted, empty, numeric text, and nonnumeric input. | PDF.js/XML and Sharp read `iso-a4.*` and `fractional-trim.*`. PDF.js and independent Skia compare mounted `trim.pdf` and `bleed.pdf`, including both page extents, form paint, and 20 sample points. The existing source-fragment pass is separate. Browser fixture `pages-pdf-bleed.json` opens Blank and uses the public palette in EN and DE to export a rectangle over trim at 12.5 pt and 0 pt. It produces `bleed-en.pdf`, `trim-en.pdf`, `bleed-de.pdf`, and `trim-de.pdf`. The external checker uses Poppler boxes and PDF.js paint on those downloads. Browser execution is pending. |
| Ordinary Original and fallback | Editor companion `card_original::placed_images_export_verified_original_or_preview_after_retirement`. The honest mount supplies exact red Original or blue preview and tests authenticated retirement before download, typed Missing/Unavailable warnings, and refusal for wrong body, no preview, or unreadable preview. Each case executes PDF, SVG, and PNG in the actual retained app command with a fixture host. | The ordinary Original oracle reads actual successful `present.*`, `missing.*`, and `declined.*` with Skia, Sharp, and Poppler. It checks placement and white paper. Refusal and retirement are Rust assertions. The independent pass so far renders reference bytes. The browser report projection has a focused React/JSDOM witness. No standalone browser journey currently supplies both local Original and distinct proxy, drives typed fallback, and asserts browser-visible warnings and download bytes together. |
| Print placement budgets | Export library `reduce::tests::planned_picture_budget_preserves_affordable_print_quality_in_either_order` covers allowances, two orders, pressure, repeated placements and skinny rasters. Export `pages` integration `print_pictures::affordable_adjacent_pictures_do_not_reduce_print_quality_by_page_order` exports 1500 × 2000 photo plus a 32 × 32 badge in both orders. | The independent checker reads mounted `print-{photo-first,badge-first}.pdf` and each matching `-png.zip` and `-svg.zip` using PDF.js, Poppler, JSDOM, Sharp and fflate. The actual compact fixture sources and old-policy Rust witness passed, as did the tiny independent reader reference. The full mounted three-format outputs and browser workflow remain unverified. |
| Unicode archive names | Export library `options::tests::page_files_have_stable_readable_names` checks the neutral cases. Export `pages`, `localized_page_archives_keep_utf8_member_names` consumes the actual SVG/PNG ZIPs and checks both local and central UTF-8 flags, exact member names and CRC. | Use Python `zipfile` on mounted `localized-svg.zip` and `localized-png.zip`. The separate Rust/Python/fflate source witness exercises nine Unicode/safety cases and fixed ASCII package members. No browser journey currently renames a document to a Unicode name and downloads both multi-page archives. |

## Mounted commands

Set absolute paths. The artifact engine has an explicitly registered `pages` target with the `testkit` feature. The editor's mounted cases compile in the `-editor-tests` companion, which already activates the editor's test support. Filtering the numberless editor product itself can select zero tests.

```sh
export LAYOUT_EDITOR="$PWD/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
export LAYOUT_EXPORT="$LAYOUT_EDITOR/⚙️engine/📤️export"
export TICKET="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE"
export SEMIO_EXPORT_PAGES="$TICKET/🗑️generated/le-pages"
export SEMIO_ORDINARY_ORIGINAL_OUTPUT="$TICKET/🗑️generated/le-original"
repo tools exec --light --language=en python3 -- -c 'from pathlib import Path; import sys; [Path(p).mkdir(parents=True, exist_ok=True) for p in sys.argv[1:]]' "$SEMIO_EXPORT_PAGES" "$SEMIO_ORDINARY_ORIGINAL_OUTPUT"

# Run the complete single integration target once to write all page/print/trim/bleed/name fixtures.
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --lib reduce::tests::planned_picture_budget_preserves_affordable_print_quality_in_either_order -- --exact
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --lib options::tests::page_files_have_stable_readable_names -- --exact
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-tests --lib command_from_action_bridges_optional_pdf_bleed -- --exact
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-tests --lib card_original::placed_images_export_verified_original_or_preview_after_retirement -- --exact
```

For one integration check, append the exact name from the matrix and `-- --exact` after `--test pages`.

## Independent output checks

```sh
repo tools exec --light --language=en node -- "$TICKET/iso-a4-oracle.mjs" "$LAYOUT_EDITOR/🎮️commands/🧵️patch-page/📏️page-format/🧪️tests/🧫️fixtures/🔣️.json" "$SEMIO_EXPORT_PAGES"
repo tools exec --light --language=en node -- "$TICKET/png-trim-oracle.mjs" "$LAYOUT_EXPORT/🧪️tests/🗂️pages/🔣️.json" "$SEMIO_EXPORT_PAGES"
repo tools exec --light --language=en node -- "$TICKET/layout-pdf-bleed-oracle.mjs" --exported "$SEMIO_EXPORT_PAGES"
repo tools exec --light --language=en node -- "$TICKET/ordinary-original-image-oracle.mjs" "$LAYOUT_EDITOR" "$SEMIO_ORDINARY_ORIGINAL_OUTPUT"
repo tools exec --light --language=en node -- "$TICKET/print-picture-output-oracle.mjs" "$SEMIO_EXPORT_PAGES" "$LAYOUT_EXPORT/🪆️reduce/🧫️fixtures/print-resolution-budget.json"
repo tools exec --light --language=en node -- --input-type=module -e 'import assert from "node:assert/strict"; import sharp from "sharp"; import { join } from "node:path"; for (const [file,width,height,dpi] of [["physical-size.png",300,150,300],["a4-300.png",2481,3508,300],["a4-600.png",4961,7016,600]]) {const meta = await sharp(join(process.argv[1], file)).metadata(); assert.deepEqual([meta.width,meta.height,meta.density],[width,height,dpi],file)}' "$SEMIO_EXPORT_PAGES"
repo tools exec --light --language=en python3 -- -c 'from pathlib import Path; import struct,sys,zipfile; p=Path(sys.argv[1]); 
for ext in ("svg","png"):
 f=p/f"localized-{ext}.zip"; body=f.read_bytes()
 with zipfile.ZipFile(f) as z:
  assert z.testzip() is None
  assert z.namelist()==[f"Plan-für-Ü-1-page-0{i}.{ext}" for i in (1,2)]
  assert all(row.flag_bits==struct.unpack_from("<H",body,row.header_offset+6)[0]==2056 for row in z.infolist())' "$SEMIO_EXPORT_PAGES"
```

## Standalone browser runs

```sh
repo capacity run --memory=1536 --cpu=1 -- repo tools exec --light --language=en bun -- "$TICKET/pages-pdf-bleed-journey.mjs" --candidate "$LIVE_PAGES" live-pdf-bleed
repo tools exec --light --language=en node -- "$TICKET/layout-pdf-bleed-oracle.mjs" --standalone "$TICKET/🗑️generated/live-pdf-bleed"
repo capacity run --memory=1536 --cpu=1 -- repo tools exec --light --language=en bun -- "$TICKET/pages-file-new-journey.mjs" "$LIVE_ORIGIN"
```

Use a new private output tag for a rerun. `LIVE_PAGES` is the candidate built from the live checkout containing these changes. `LIVE_ORIGIN` is a served version of that same candidate. The File New browser journey verifies live physical A4 SVG and the saved prior document. It has no PNG density, PDF Original, print-placement, or Unicode ZIP assertion.

The only acceptance preparation that changed code was adding the existing workspace pixels codec as a test-only companion dependency. The Layout artifact Cargo.lock was the sole tracked or unignored lock with that companion entry. The TOML witness confirmed the manifest change and that one existing lock row, with no version or source changes (`20261227T125116711Z-35487-6p2ur9`). No mounted test or browser was started in this audit.

For the PNG print pair, run `repo cargo --store=shared --configuration=prototype -- test --locked -p semio-s-artifact-layout-layout-engine-export --test pages print_resolutions_download_as_compressed_png -- --exact` with `SEMIO_EXPORT_PAGES` set to the ticket output directory. Copy the neutral export page law to `law.json` in that output directory, then run `physical-size-oracle.mjs <fixture-folder> --print` to validate the mounted downloads with Sharp. Rust syntax and the ISO A4 dimensional conversion agreed in `20261227T133818680Z-41935-be2gl8`.


## Sequential full-resolution PNG archive

The [two-sheet PNG ZIP replay acceptance](./two-a4-png-replay.md) verifies exact Original read order and retirement, 300 dpi and distinct paint, archive framing, UTF-8 filenames and CRCs. The isolated native and decoder checks passed. The mounted direct, card and mixed cases share one export-library test selector.

## Subsequent focused checks

| Workflow | Isolated result | Mounted release |
| --- | --- | --- |
| Ordinary Originals on two 300 dpi A4 PDF sheets | The bounded writer reopens the two exact sources in page order, retires each before opening the next and embeds each 2481 × 3508 color and alpha resource. PDF.js verified both masks and paint. | Direct and mixed-page regression staged. |
| Ordinary Originals in a two-sheet 300 dpi PNG archive | The retained writer validates a page and retires it before encoding the next. Sharp and fflate verified two 2481 × 3508 images, 11,811 pixels per metre, color and alpha, UTF-8 filenames and ZIP/PNG CRCs. | Direct, placed-card and mixed fallback paths remain to verify on the mounted Layout. |
| Localized PDF text with decomposed accents | PDF.js copied the expected English and German NFC and NFD strings, including punctuation and ß. Visible raster bytes matched. SVG retained its shaped outlines. | Mounted PDF and SVG test staged. |
| Two visible card previews at the pending budget | The old allocator evicted the prior window’s published card. The repaired actual scheduler agreed with SQLite in six neutral cases and retained the active old job until its owner retired. | Mounted Card Host case staged. |
| Page selection at bit-set boundaries and extremes | SQLite and the extracted native PageSet implementation agreed on ten cases. The previous native implementation overflowed at the maximum index. | Mounted options coverage staged. |

[PDF replay](two-a4-pdf-replay.md) · [PNG replay](two-a4-png-replay.md) · [Localized export](localized-export-text.md) · [Preview scheduling](layout-preview-pressure.md) · [Page selection](layout-export-page-selection-performance.md)

These fixes belong to live Layout. The a048 guest and 8db host proof remains on its previously sealed scope.

## Browser print selection

`pages-print-selection.mjs <Pages build> <en|de> [short output tag]` is staged for the next live build. It names a Blank A4 document through Inspector, adds two A4 sheets, selects nonadjacent sheets 1 and 3 through the published Pages command field, and reads actual SVG and 300 dpi PNG ZIP downloads. A separate selected single-page 600 dpi PNG exercises the public density selector without consuming two print-size pages in one run. The same fixture expects the two exact UTF-8 German stems, archive central and local UTF-8 flags and order, physical SVG point dimensions, PNG 2481 × 3508 at 300 or 4961 × 7016 at 600, and pHYs 11811 or 23622. Independent Sharp, fflate and JSDOM references accepted all four formats and rejected wrong density and wrong-name controls in `20261227T161259357Z-55794-48o2j8`. Browser verification of that journey remains pending.

## PNG working color

The actual Layout PNG initializer and row writer now declare sRGB and gAMA. Independent Sharp and chunk CRC verification checked exact RGBA values, 300 dpi, unchanged compressed bytes, and bounded append turns with noisy data. The PNG framework test is mounted. The browser package journey remains pending. [Print export color audit](print-export-color.md)
