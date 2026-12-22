# Long brush and eraser strokes

Status: the single-leaf design is implemented. No Rust was compiled or run.

`X` = the raster `✳️any` subset. `H` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned`.

## Design

- One `paint-stroke` leaf per stroke, published at release. No artifact transaction is open while drawing, so `rolled`, the streamed transaction and `rollover-too-long` are gone. Nothing else needs them.
- Two bounds: 2,048 points per dispatch and per rasterization chunk (`RASTER_STROKE_MAXIMUM_POINTS`, unchanged value), 131,072 points per leaf (`RASTER_STROKE_MAXIMUM_LEAF_POINTS`: about 18 minutes of drawing at 120 Hz, 2 MiB of points). A longer stroke is refused with `raster.paint.stroke-too-long` (en, de), never shortened.
- Rasterization: chunks of 2,048 points, sharing one point, all painted from the same original pixels; per pixel the painting farthest from the original is kept (`keep_strongest`). Coverage is a maximum over segments and every brush law is monotone in it, so this equals the unbroken stroke.
- Window transient: brush header, fewer than 512 unsealed points, and sealed pages shared by `Arc` (at most 256). A tick copies no sealed point.
- Preview: paints only the previous last point plus the new ones, seeded from the previous preview image, merged against the base pixels. The whole leaf is repainted only at release, when the base moves (`refresh`) or when no preview fits the base revision.

## Changes

- `X/🧬️schema/🧬️mutations/🖌️paint-stroke/🦀️.rs`: leaf maximum, `stroke_chunks`, `keep_strongest`, chunked `stroke_region`, `PreviewSeed { image, chain }`, `fingerprint` without the count argument.
- `X/🧬️schema/🧬️mutations/🖌️paint-stroke/🧬️schema/🔣️.json` and `X/🧬️schema/🧬️mutations/🟦️.ts`: leaf maximum 131,072. The command schema keeps 2,048. I found no point maximum in GraphQL or proto.
- `H/🔲️pixel-compute/🦀️.rs`: chunk loop, scratch window, seed and merge phases.
- `H/🔲️pixel-source/🦀️.rs`: unused `substitute` removed. `H/🔲️pixel-result/🦀️.rs`: preview key chained to the previous preview.
- `X/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️composite/🫧️transient/🦀️.rs`: pages, `refused`, footprint.
- `X/✏️editor/🎮️commands/🖌️paint-stroke/🦀️.rs` and `🧵️work/🦀️.rs`: no cut-off, paged extension, single publication, fault notice.
- `X/✏️editor/🧵️retained-commands/🦀️.rs`: output bound for a long leaf. The raw input bound stays at 2,048 points.
- `X/🧬️schema/📢️fault-notices/🦀️.rs` and its fixture: `rollover-too-long` replaced by `stroke-too-long`.
- Tests: transient and work tests and fixtures rewritten; `H/🧪️tests/stroke-performance.rs` with new fixture `🧫️fixtures/🧵️long-strokes/🔣️.json` (preview and commit equal an unbroken reference: opaque 9,000 points, translucent and soft 2,100 points); `X/✏️editor/🧪️tests/🧪️stroke-stream-transactions/🦀️.rs` (one leaf, one undo, cancel leaves nothing, other edit and keyboard stamp accepted mid-stroke).

The two earlier leftovers are addressed: a 2,048-point dispatch onto a long stroke is now ordinary, and a keyboard stamp is no longer refused. A stamp or any other one-shot still ends the open stroke as `captureLost`, so that stroke is dropped. That behaviour is older than this work.

## Test results

- `bun test` on `X/✏️editor/🎮️commands/🖌️paint-stroke/🧵️work/🧪️tests/🟦️.ts`: 3 pass, 0 fail, 9,086 checks. On a blank canvas, chunks merged as `keep_strongest` does equal the unbroken stroke (maximum alpha of independently cut pieces, taken by `sharp`) for opaque, translucent and soft brushes. With the merge replaced by "last painted wins", the soft case fails.
- `bun test` on `X/🧪️tests/📢️fault-notices/🟦️.ts`: 7 pass, 0 fail.
- This TypeScript test checks the merge law with the TypeScript rasterizer. It does not run the Rust code.

## Not met or unverified

1. Nothing Rust is compiled or run, so preview, commit, undo and cancel are unproven.
2. A tick still costs time proportional to the image size (source copy, seed copy, hash, new preview asset). It does not grow with the stroke, apart from cloning up to 256 page references.
3. Release, base move and stale preview repaint the whole stroke: chunked and cancellable, but proportional to its length.
4. Whether a long leaf survives persistence and sync is unverified. `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` is 262,144, which may stop a leaf of more than roughly 16,000 points. Check this first.
5. Eraser and mask strokes past 2,048 points have no fixture of their own.
6. Crate admission: following `#[path]` modules, `editor-commands` measures 288,241 source bytes, over the 262,144 limit. The same files at `HEAD` measure 273,215; my two files differ from `HEAD` by about 3 KB. The brief's figure was about 244 KB, so my count may include more than admission does.

## To compile and run

- Editor commands tests (`appending_past_the_chunk_size_cuts_no_sample`, command and samples tests).
- Editor modes tests (composite transient).
- Host tests `pixel-work` and `stroke-performance`.
- Raster editor `stroke-stream-transactions` and fault-notice tests; mutations-pixels tests.

`long-strokes-seam-probe.ts` is the old measurement of the seam problem; the fixture tests above replace it.
