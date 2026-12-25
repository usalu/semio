# 🫧️ Content-aware fill (2026-12-24, second version)

Kernel crate `🧰️framework/🔨️modules/🔲️pixels/🫧️content-fill` (`semio-framework-pixels-content-fill`), written in `/private/tmp/f1`.
Patch against `/private/tmp/l1`: `feature-content-fill-on-l1.patch` (`patch -p1`; dry run clean). It adds the folder and one entry in
`📋️build-owners.json`. Nothing is connected to the editor.

**State:** TypeScript: 28 tests pass, strict `tsc` is clean. **Rust: uncompiled and untested** (no cargo); only `rustfmt` has read it.
That Rust, wasm and TypeScript give the same bytes is designed for and pinned by shared fixtures, but **not verified**.
13 files, 195 KB, 3 609 lines (limits 32 / 256 KB / 4 000; little room for more).

## Algorithm

1. Window = selection bounds grown by the margin (default `max(64, min(256, longest side))`), read tile by tile, premultiplied.
2. **Edges** (`🧭️structure`, `continueLines`, on by default): on the rim, strong straight edges that lead into the hole are located to
   1/16 px with their direction and the two colours beside them. Two that match are joined by a cubic curve, and a 4 px band along
   it is laid from both ends where they agree. The search then takes the band as given. Offset (bent) joins only if each edge is the
   only one of its colours; more than five alike is a texture and is left to the search.
3. Pyramid by 2×2 averaging, up to 8 scales. The coarsest hole starts as a membrane (diffusion) of its rim.
4. Per scale, coarse to fine: PatchMatch (propagation, shrinking random probes; up to 8 passes on coarse scales, 4 and 2 on the two
   finest) and a vote per covered pixel. Patches may be shifted in tone by at most 32 per channel (a shift costs a quarter of what
   it removes); a far source costs at most 1 per compared pixel, so of two alike the nearer wins. A vote weighs
   `(256·(best+16)/(mean+16))⁴`.
5. A membrane at half resolution bends the fill's tone to its rim (`adaptTone`).

Integers only; random words are a hash of seed, scale, pass, pixel, probe. `smoothFill` / `smooth_fill` is the separate diffusion
fill for blemishes up to 64×64.

API: `new ContentFillJob(source, bounds, {seed, patchRadius?, margin?, adaptTone?, continueLines?})`, `step(budget = 100 000)` →
`{done, total: 1000, work, scale, scales, picture, finished, cancelled}`, `pieces()`, `picture(tile)` → `{rect, runs, samples}`,
`cancel()`, `peak`. `source` = `width`, `height`, `read(rect, rgba)`, `cover(rect, coverage)`; originals are read again for the
picture, so the layer must be the job's snapshot. No whole-result buffer exists.

## Limits and refusals

Selection bounds ≤ 1024×1024; patch radius 2..4 (default 3); margin 16..256. Codes with EN/DE text: `content-fill.selection-empty`,
`.selection-covers-all`, `.no-source`, `.selection-too-large`, `.invalid`.

## Steps and memory

Work is counted in compared or written pixels. A step ends at its budget and overshoots by at most one piece (≤ 32 768, a tile);
tests assert `work ≤ budget + 32 768` (up to 1024²) and, at 1024², `peak ≤ 32 MiB`. Measured max work per step: 114 688.

| Selection | Kernel state, peak | Longest step | 99th percentile | Steps | Time | Process footprint (bun) |
|---|---|---|---|---|---|---|
| 128² | 1.1 MB | 4.3 ms | 3.6 ms | 186 | 0.15 s | 46 MB |
| 512² | 9.1 MB | 5.0 ms | 1.9 ms | 2 528 | 1.5 s | 107 MB |
| 1024² | 25.5 MB | 6.6 ms | 1.4 ms | 9 695 | 5.8 s | 183 MB |

Machine load ≈7 for this table (brick with gradient, default margin). At load ≈12: 8.6–10.3 s at 1024², and 13–47 of 9 695 steps
took over 8 ms (up to 65 ms) although their work was the same: scheduling and garbage collection, so no wall-clock guarantee on a
busy machine. First version: longest step 64–360 ms, footprint 339 MB at 1024², estimated Rust state ≈100 MB.

The state figures are the sizes of the arrays; Rust allocates the same ones (not measured), plus one tile of transient buffers.
Per window pixel: 4 B colour, 1 B flags; per pixel of the selection box: 4 B match, 2 B cost, 3 B shift; coarser scales are freed
as soon as the next finer one has taken them over.

**Trade-off:** only the margin costs quality. At 1024², margin 128 gives 21.2 MB and mean error 9.6 against 25.5 MB and 3.85 at
margin 256 on the brick test. 256 fits the 32 MB, so it is the default.

## Quality

Mean error per channel over five seeds, first version → now (256² scenes, 71 px round hole; fixed cases in the tests):

| Case | Before | Now |
|---|---|---|
| curved horizon | 15.8 | 8.7 |
| slanted horizon | 6.1 | 4.3 |
| two crossing lines on two planes | 15.2 | 7.7 |
| brick | 3.8 | 3.8 |
| gradient | 0.17 | 0.16 |

Pictures `🗑️generated/content-fill2-{horizon,slope,lines,car,roof,ladder}.png`: original, selection, first version, now.

- **Edges:** horizons and crossing lines now run through. The curved horizon keeps a small wrong sliver.
- **Car:** the reddish-brown block right of the graffiti is gone. The ground's colour is practically unchanged: filled
  184.6/174.2/169.6 against 187/178–180/169–175 beside and below, i.e. inside the spread of the neighbours. A second correction
  (evening 8 px cells against a membrane of the surroundings) made it worse (181.8/170.6/164.4, gradient 0.17 → 0.66) and was
  removed; the rim membrane is the only gradient-domain correction.
- **Roof: not improved.** The edge finder finds no usable pair (one side is foliage) and a window-like block appears beside the
  leaves. The first version's picture at seed 1 was luck: its seeds 2–5 showed the same block.
- **Ladder:** about as before.
- Still failing: partly selected objects, perspective, faces, unique structure; patches are neither rotated nor scaled. A strong
  colour within reach of the coarse patches can leave a thin streak in an otherwise empty (transparent) fill on some seeds.

## Connecting it (tile switch, read from `/private/tmp/r6`, unchanged)

There a pixel mutation is an intent plus a `RasterWitness {input, result, base}`: applying it adopts the stored result tiles when
the witness was authored for this input and intent, and otherwise derives them again. Only touched tiles are stored, so the
65 536-byte sample limit of `write-pixel-region` does not matter; do not go through that leaf.

- New action `ContentFill {seed, patchRadius, margin, adaptTone, continueLines}` in `pixels/🪄️materialize` with the selection as
  usual (runs or tiled mask), and a leaf `content-fill` in the raster mutations (`…/🧬️mutations`, beside the other pixel leaves,
  through `🧱️tile-edit`: `intent`, `selection`, `references`, `diff`, `inverse`). `PlannedKind::ContentFill` in `🪄️authoring`.
- The author runs `ContentFillJob` as its materialization job: it asks for missing tiles (`AuthorStep::Missing`), implements
  `FillSource` over `ResidentTiles` and the selection, spends the step budget while the context does not yield, then writes the
  `pieces()` into the tiled image and witnesses the result. Progress: `done/1000`, stage label EN/DE; cancel = drop.
- Command `fillFromSurroundings {layerId, seed}`: add to `RASTER_PIXEL_EDIT_TOOL_IDS` and `PUBLICATION_CONTRACTS`, plan like
  `fill_selection_edit`, pixels only, require a selection; refuse or keep alpha on alpha-locked layers.
- **Replay:** if another edit reaches the layer first, the witness no longer matches and the materializer must run the fill again,
  seconds long. So the derivation must be resumable there too, and native and wasm must agree byte for byte: verify the Rust
  twin before wiring this, or decide that a fill over a changed input is refused.

## Preview: what the canvas needs (`surface-paint` in `/private/tmp/l1-split`, unchanged)

The held-preview `Patch` is enough, with no new drawing code:

- `extent` = layer image size; `rect` = `[x0, y0, x1, y1]` of the selection bounds in image pixels;
- `PatchPixels::Cropped { pixels, blend: Replace(mask) }`: `pixels` = straight RGBA8 rows of `rect` (4·w·h bytes), `mask` = 1 for
  pixels named by `runs` (w·h bytes). At most 5 MiB at 1024², far below `HELD_PREVIEW_BYTES` (128 MiB).
- Generation = `progress.picture` (1 … scales + 1). A newer one replaces the held patch: `remove(press)`, then `add`; only the latest
  matters, so undelivered older ones can be dropped. Coarse generations are the same size, upsampled by the kernel.
- The press id of the command goes into the guest's press ledger, so the last patch stays until the picture contains the edit;
  cancel is `withdrawn`.

**Missing:** today a held preview is made by the host from its own gesture. Here the pixels come from the guest, so a guest→host
message is needed: `{press, generation, rect of one piece, rgba, mask}`, one per tile (≤ 80 KiB; 64 per generation at 1024²), shown
once all pieces of a generation are there. `ArtifactCommandWorkStep`'s `preview` carries only the stage label.

## Open

- Compile and test the Rust through `repo`
  (`cargo test --manifest-path 🧰️framework/🔨️modules/🔲️pixels/🫧️content-fill/📦️packages/🦀️rust/Cargo.toml`); expect compile errors.
- TypeScript tests: `bun test ./🧰️framework/🔨️modules/🔲️pixels/🫧️content-fill/🧪️tests/🟦️.ts`. Not in the pixels task
  descriptor's `testRoots`; no TypeScript package export.
- Time: the finest scale is over half; the 1024² sharp picture comes late (coarse ones within the first seconds).
- Quality: exclude-from-source brush, mirrored and rotated patches, user-drawn guide lines (would help the roof).
