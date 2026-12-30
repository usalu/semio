# Bounded lossless PNG row target

The live funded PNG decoder can emit caller-funded RGBA8 row prefixes. The consumer provides the destination slice and a decoder-issued row position. Each copy is bounded by the current scanline, destination length, work units, item grant, and copy bytes. A stale position or denied grant leaves the destination and cursor intact. The decoder pauses before reconstructing another row and can be cancelled and retired from that pause.

Both vector input and paged input use the existing PNG validation, deflate, filters, pixel conversion, and retirement stages. The new constructors set a per-row bound checked against both packed and expanded width at IHDR. The decoder reuses two bounded packed row buffers and its existing codec state. Paged admission transfers the original encoded pages under the existing custody grant. It does not allocate a dense or paged output raster. The existing pixel-count and encoded-byte limits still apply. Adam7 input remains available through the existing raster modes.

Rows are provisional until completion. The fixture has five filters, two IDAT chunks, visible stripes and transparent samples with retained RGB. A second PNG has the same encoded body with a damaged final Adler value and a corrected chunk CRC. The row target produces the provisional pixels and then refuses the invalid stream. The comparison test proves both existing raster modes still produce all 30 expected pixels.

## Evidence

- Nine mounted native PNG tests passed, including three for the row target and retained raster compatibility. The actual live PNG crate was compiled alone against a coherent warm native dependency cache. Repo run `20261227T131442147Z-52037-cmuuct`.
- Sharp independently reproduced every RGBA value, and zlib independently refused the damaged final Adler value. Repo run `20261227T131305841Z-45831-ad1e7n`.
- There was no dependency rebuild or Pages build for this change.

Run the exact mounted tests and the independent decoder from the repository root.

```sh
repo test-rust --language=en \
  semio-framework-pixels-png::png_decoding::row_target_tests::png_row_target_matches_neutral_filtered_pixels_and_preserves_owned_sources \
  semio-framework-pixels-png::png_decoding::row_target_tests::png_row_target_refuses_interlace_width_cancellation_and_bad_final_adler \
  semio-framework-pixels-png::png_decoding::row_target_tests::png_full_raster_modes_still_return_the_same_neutral_pixels

repo tools exec --light --language=en node -- \
  '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/png-row-target-oracle.mjs' \
  '🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🧪️tests/🧫️fixtures/row-target.json'
```

## Remaining export integration

Layout still uses its existing image raster limits. The PDF consumer needs to connect the [funded replay handoff](png-row-replay.md) to its image and soft-mask passes, retain the verified source digest before export publication, and exercise cancellation across decoder and writer custody. The PNG painter needs bounded band replay for placement transforms, a proof that source resolution follows print sizing under the placement budget, and independent pixel samples at full-sheet print dimensions. The integration design and A4 acceptance coordinates are in [Bounded full-sheet print images](bounded-full-sheet-print-images.md).
