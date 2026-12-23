# 🖼️ Image card

`C/🧩️extensions/🖼️image` (`C` = the card module). Kind `image`, crate `semio-s-artifact-layout-card-image`.

## Behaviour

- Fields: `fit` (contain, cover, stretch), `focusX`, `focusY`, `radius`, `opacity`, `flipHorizontal`, `flipVertical`, `cropLeft/Top/Right/Bottom`, `grayscale`.
- Drawing: one clip group (rounded visible rectangle) around one `CardImage`; a flip is a negative-scale group around the image.
- `CardImage` holds only the whole stored pixels of the visible part, so exports carry no hidden picture content beyond a partial edge pixel.
- `Exact` never resamples. `Preview` averages whole blocks (alpha-weighted) down to the screen resolution; a JPEG is first
  decoded at 1/2, 1/4 or 1/8 (reduced inverse DCT) when the screen needs no more.
- Limits: 64 megapixels for PNG and JPEG, 16 for GIF, 64 MiB of source.
- Flip is applied to the cropped picture; `focusX/Y` are in card terms (0 = left/top edges align), also for the letterbox of `contain`.
- JPEG and PNG EXIF orientation is applied; GIF shows the first frame.
- Warning `image-low-resolution` under 150 ppi. Refused: `image-missing`, `image-unsupported`, `image-broken`, `image-too-large`, `image-crop`.
- Steps: header probe (size, placement, placeholder partial), framework decoder turns, output rows. Decoders are retired in `Drop`, so cancelling is safe.

## Reuse of the framework decoders

`pixels` png/jpeg/gif jobs, raster orientation, `retire_funded`. The tree is **not** small: about 70 workspace crates plus `serde`, `serde_json`, `syn`.
A cold test build takes under a minute (`-j4`). The kind cannot build with bare `rustc`, so `card-tests.sh` runs kinds that depend on framework crates through cargo
(throwaway package in `$OUT`, target in `$CARD_TARGET` or `$TMPDIR/semio-card-tests`); other kinds are unchanged.

## Tested

- `card-tests.sh 🔷️shape 🖼️image`: contract 6, shape 2, image 12, all pass. Image: shared laws for 20 cases at two sizes (turn-size invariance, preview vs exact),
  closed-form fit/crop/flip/gray/opacity/preview/orientation/ppi checks, refusals, every 7th byte damaged in four files, progress.
- `SEMIO_CARD_SVG=<out> bun test <kind>/🧪️tests/🟦️.ts` against sharp: PNG (RGBA, RGB interlaced, palette, 16-bit, gray) and GIF identical; baseline, progressive and
  rotated JPEG peak 1; 4:2:0 JPEG mean 1.02, peak 8 away from colour edges (78 on them: the framework decoder upsamples chroma differently from libjpeg);
  crop, flip, gray, opacity match.
- All 20 SVGs looked at, rendered by librsvg (sharp) and Chromium.

- Reduced JPEG previews: all 8 EXIF orientations on a 93×61 picture stay in place (with and without crop and flip); against
  sharp's full decode averaged block by block: mean 0.27, peak 14.

## Decoder speed (follow-up)

Release, single thread, Apple silicon with two other cargo builds running. 12 MP = 4000×3000, noisy (`q90` JPEG 3 MB, PNG 36 MB).

| | before | after |
|---|---|---|
| framework blocking decode, JPEG | 2481 ms | 290–300 ms |
| framework blocking decode, PNG | 4826 ms | 375 ms |
| card `Exact`, JPEG | 2.6–2.9 s | 290–330 ms |
| card `Exact`, PNG | 4.5–4.9 s | 375–420 ms |
| card `Preview`, JPEG (decodes at 1/4) | 2.6 s | 135 ms |
| card `Preview`, PNG | 4.5 s | 370–385 ms |
| longest card turn at 16 units | 11.4 ms | 4.5 ms |

63 MP (8192×7680, smooth): JPEG 4:4:4 1.6 s, PNG 1.6 s. A first run under load measured PNG at up to 580 ms for 12 MP.

What changed:
- deflate: 9-bit Huffman lookup, the block state is stepped in place instead of moved per byte, `advance_run` for batches, no
  modulo in the history ring, CRC-32 eight bytes at a time.
- PNG: checksum, inflate, output clearing and pixel conversion run in batches; a row is unfiltered when it is whole.
- JPEG: cosine table, one-term lines skip the sum, bits taken a byte at a time, code lookup from peeked bits, batched entropy,
  transform and colour conversion; `reduce(1|2|4|8)` in Rust and TypeScript.
- A batch charges exactly what its actions cost one at a time (items, copied bytes, work), and asks `continue_work` per action.

Limits and memory: decoders allow 64 MP (`MAXIMUM_PNG_PIXELS`, `MAXIMUM_JPEG_PIXELS`), 16384 per PNG side, 64 MiB of source.
PNG peak is the RGBA output plus source (measured 257 MB at 63 MP). JPEG working memory is capped at 1.5 GiB
(`MAXIMUM_JPEG_WORKING_BYTES`); 63 MP measured 1.2 GB at 4:4:4 (about 0.74 GB expected at 4:2:0). `ImageDecodeJob`, its
`EncodedDecodeLimits::MAXIMUM`, the raster editing contract (`MAX_IMAGE_PIXELS`) and GIF stay at 16 MP.

Checks:
- Pixels byte-identical to the TypeScript decoders: every PNG and JPEG card fixture and both 12 MP files at full size; four
  fixtures and the 12 MP JPEG at 1/2, 1/4, 1/8.
- sharp: PNG identical (12 MP too); JPEG differences as before the change.
- Framework: TypeScript PNG, JPEG and image decode tests 165 pass; `pixels-png` 5 pass (gif, image and jpeg packages hold no
  tests); deflate 33 pass, 3 fail as before (two missing files in the wrapper, one allocation law).
- PNG/JPEG companion laws: 18 pass, 4 fail as before on `progress.work - work <= items`, which counts work as items. With
  only that line removed for a run (then restored), all 22 pass.
- `deflate`, `pixels-codecs` and `pixels-tests` are not root workspace members, and `semio-framework-pixels` did not compile
  (another session mid-edit in compositing), so deflate and the companion laws ran through throwaway wrapper packages.

## Not tested / open

- `repo` tooling, clippy, engine and editor hosts, the registry test, GIF and companion GIF/image laws: not run.
- A PNG near 400 ms has little margin: heavily filtered noisy files are the slow case.
- A paged-source JPEG still returns after every 32-byte window, so it did not get faster in entropy decoding.
- The host still decodes again on every card re-run; caching decoded assets by hash would need a contract addition.
- ICC profiles and gamma are ignored; CMYK JPEG is untested.
