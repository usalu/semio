# Forward PNG row window for 300 dpi export

An A4 page at 300 dpi rounds to 2481 × 3508 pixels. The current resident image allocator reduces a single full-sheet Original to 1722 × 2435 under the 4,194,304-sample cap, even though the page still encodes at the requested dimensions and reports 11,811 pixels per metre. That calculation follows the live `ImagePlan::target` and `reduced_size` operations. Sharp independently reproduces the lost one-pixel contrast when the source is reduced to those resident dimensions.

## Implemented and verified

- `PngRgbaRowWindow` retains up to four complete RGBA rows and uses 39,696 bytes of sample storage at the A4 width. Window birth quotes actual retained capacity and initializes a bounded prefix. Row copying goes straight from the funded decoder into a ring slot and uses one Work unit per copied sample. Denied work leaves the cursor and readable range intact. A row is unavailable while it is being overwritten. A failed or cancelled copy revokes the window.
- The production resident painter and the forward sampler share the same bilinear taps, premultiplied accumulator, source-over operation, pixel-region clipping, and final coverage against white paper. The forward geometry accounts for the fractional right and bottom edges. A4 row demand was monotone over all 3508 output rows and needed at most three complete source rows at a time. The four-row allocation covers the wider apron allowed by smaller exact-forward fixtures.
- All 13 native PNG crate tests passed, including ring wrap, denied copy, incomplete row visibility and cancellation. Repo run `20261227T134040091Z-51113-bi3jp7`.
- Three native sampling tests passed, including resident parity, A4 apron order, opacity and fractional trim. Repo run `20261227T134626587Z-71944-metjl5`.
- The isolated live decoder, window, sampler and row encoder wrote a PNG from the neutral multi-color alpha fixture. Sharp independently read its samples, coverage and density. Repo runs `20261227T134600258Z-70011-e0jsq5` and `20261227T134626573Z-71943-l7vma4`. This was a small end-to-end component fixture with A4 geometry tested separately.

## Production integration seam

`OriginalImage::advance` must keep its existing verified source gate. The PNG branch can classify an exact forward full-sheet ordinary noninterlaced PNG Original at the selected 300 dpi extent after the paged digest completes. Admit the row decoder and window in a single placement-owned fidelity state. Exclude that placement from the resident allocation only after the new owner has been admitted. Keep existing resident behavior for noneligible placements.

`encode_one` installs the funded pre-paint turns, between fidelity preparation and `emit_output_one`. During `PngRowSection::Fill`, fund the oldest missing source row for `ForwardSheet::rows(encode_cursor)`. The source supplies a paid prefix only when the decoder reports a complete filtered row. Continue filling until the complete apron is present, and stop consuming source rows until the painter advances to the next output row. Propagate its pending state without moving the shape or pixel cursor.

`paint_png_row` can reach the windowed image in the middle of a paint turn, while processing earlier shapes. Check row availability before starting that image's per-pixel work. Return to the funded pre-paint turn on a miss. Keep shape order, current source-over and trim behavior. The final output row stays provisional until the decoder has validated terminal stream integrity. Close the decoder and window under their original retirement authority before finishing the image and allowing the PNG encoder to seal the page or archive member.

The [live forward row gate](./png-forward-gate.md) now connects the selected single-page ordinary full-sheet PNG Original. The other cases described here still use the existing resident image plan. A native mounted integration test must assert the 300 dpi samples on both sides of successive source-row transitions and at the fractional trim edges. It must also cover a late corrupt checksum and cancellation after a window loan and before IEND, with no sealed publication and complete retirement.

## Reproduce the isolated witness

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
OUT="$TICKET/🗑️generated/png-forward-window"
LAW="$EDITOR/⚙️engine/📤️export/🎨️faithful-primitives/png-forward-window.json"

repo test-rust --language=en \
  semio-framework-pixels-png::png_decoding::row_target_tests::png_forward_window_rotates_only_fully_funded_rows \
  semio-framework-pixels-png::png_decoding::row_target_tests::png_forward_window_does_not_publish_a_cancelled_partial_row

repo tools exec --light --language=en node -- "$TICKET/png-forward-window-oracle.mjs" "$LAW" --prepare "$OUT"
repo tools exec --light --language=en python3 -- "$TICKET/png-forward-window-probe.py" "$EDITOR" "$TICKET"
repo tools exec --light --language=en python3 -- "$TICKET/png-forward-window-probe.py" "$EDITOR" "$TICKET" --paint
repo tools exec --light --language=en node -- "$TICKET/png-forward-window-oracle.mjs" "$LAW" "$OUT/forward-output.png"
```

The Python probes use the existing coherent native framework cache on this machine. A complete Layout compilation and the sealed Pages build were outside this verification.
