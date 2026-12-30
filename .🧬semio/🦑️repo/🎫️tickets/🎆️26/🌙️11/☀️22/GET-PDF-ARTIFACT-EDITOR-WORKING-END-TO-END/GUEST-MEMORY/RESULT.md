# Guest linear memory of the PDF 1.7 editor: open and save

Measured 2026-12-23 on macOS arm64, bun 1.4.2 (JavaScriptCore, JSPI).

## What was measured

- Module: `semio_hub_stdio_pdf_1_7_editors_component.core.wasm`, built 2026-12-22 22:12 local, 173,565,099 bytes, sha256 `e636c43b672aec5926bf215d82fa416c8eeb07cdb7cae2856b417591635bdb32`, app `s.stdio.pdf@1.7/*#editor`.
- Module directory: `~/Library/Caches/semio/state/3f08bbea/b/p/m/c/ea61fa7cfa0d8a9cc817defa349ca8f7350fae5f7e5c7e741824efda645a9aef/browser/prototype/modules` (read only).
- Host: the built `🌉️bridge.js` and `🧵️shard/🟨️shard-worker.js`, driven by the working tree's `loadPluginModule`, `createApp`, `openNaturalSource`, `downloadDeclaredMediaFileV1` and `exportAppMedia`. The worker runs on the harness thread behind a `Worker`-shaped door. The host sources are newer than the module.
- Value: `memory.buffer.byteLength` of the one exported memory, sampled at every worker reply. Linear memory never shrinks, so every number is a high-water mark. Allocator fragmentation and free blocks are included and not separated. MiB = 1,048,576 bytes.
- One process and one fresh instance per file.

## Commands

```sh
cd ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/GUEST-MEMORY"
BUN="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
M="$HOME/Library/Caches/semio/state/3f08bbea/b/p/m/c/ea61fa7cfa0d8a9cc817defa349ca8f7350fae5f7e5c7e741824efda645a9aef/browser/prototype/modules"
"$BUN" guest-memory.ts "$M" 0.1 1 2 4 8 10 12 16 text:0.25 text:1 text:2 text:4 text:6 text:8 text:12 text:16
GUEST_MEMORY_EXPORT=media-out "$BUN" guest-memory.ts "$M" 1 4 8 10 text:1 text:4
"$BUN" guest-memory.ts "$M" --ceiling
```

`GUEST_MEMORY_TIMEOUT_SECONDS` limits one file (default 600). `GUEST_MEMORY_DUMP=1` adds reply payload text to the timeline. A file is skipped below 4 GiB available memory. Output (PDF, JSON with per-turn timeline, log) goes to `../🗑️generated/guest-memory/`.

## Files

- Image: pages of incompressible RGB samples, about 3 MiB per page from 6 MiB up, one page below. It differs from `large_image_file` in one point: each image has its own resource name (see failure 1).
- Text: uncompressed `Tj` content streams, 56 lines per page, one Helvetica shared by all pages.

## Plugin baseline

| Moment | MiB |
|---|---|
| First reply after activation (instantiated) | 22.75 |
| Editor instance born | 81.25 |

One intermediate reply read 71.56 MiB. The 81.25 MiB includes the 8 MiB stack.

## Phases

| Phase | Source of the boundary | Status |
|---|---|---|
| Source received | host progress after the last page is acknowledged | measured |
| Decode finished | the guest sends no stage name or decode progress to the host | **not measured** |
| Pack exported | same | **not measured** |
| Document published | `natural-source-ack complete accepted` | measured |
| Saved | export sink or `media-out` returned all bytes | measured |

Between the last page and publication there are 10 to 240 turns that carry only surface patches and, at the end, the typed-operation result. In the 4 MiB text file the last of them grew memory by 51 MiB (135 → 186) together with the result messages. That this step is the publication is **inferred**.

## Measured (MiB)

| File | Source bytes | Received | Published | Saved, segmented | Saved, media-out |
|---|---|---|---|---|---|
| image 0.1 | 103,337 | 81.4 | 83.3 | 83.3 | |
| image 1 | 1,044,964 | 82.6 | 86.4 | 87.4 | 91.4 |
| image 2 | 2,092,339 | 83.8 | 90.7 | 92.7 | |
| image 4 | 4,192,038 | 86.4 | 99.3 | 103.3 | 119.3 |
| image 8 | 8,383,840 | 91.6 | 116.5 | 126.6 | 160.4 |
| image 10 | 10,479,702 | 94.2 | 125.2 | 135.2 | 174.7 |
| image 12 | 12,560,317 | 96.8 | 133.8 | failed (136.8) | 184.7 (after the failed try) |
| image 16 | 16,761,140 | 102.0 | 151.1 | failed (154.2) | 234.4 (after the failed try) |
| text 0.25 | 261,967 | 81.6 | 87.5 | 87.5 | |
| text 1 | 1,054,589 | 82.6 | 108.1 | 108.1 | 108.1 |
| text 2 | 2,115,516 | 83.9 | 134.1 | 134.1 | |
| text 4 | 4,238,731 | 86.5 | 186.3 and 199.0 | = published | 199.0 |
| text 6 | 6,371,799 | 89.1 | refused (127.8) | | |
| text 8 | 8,516,966 | 91.8 | refused (132.0) | | |
| text 12 | 12,807,303 | 97.1 | refused (130.9) | | |
| text 16 | 17,103,108 | refused at open (above the source ceiling) | | | |

Spread: image 8 gave the same published and saved value within 0.1 MiB in three runs. Text 4 gave 186.3 once and 199.0 twice for publication.

Unedited documents were saved. Segmented export returned as many bytes as the source; `media-out` returned 71 bytes (12 MiB) and 88 bytes (16 MiB) fewer. Byte content was not compared. Saving after an edit was not measured.

## Fits

`peak MiB = constant + slope × source MiB`, least squares.

| Data | Slope (bytes per source byte) | Constant MiB | Largest residual MiB | Points |
|---|---|---|---|---|
| Image, received | 1.30 | 81.2 | 0.0 | 8 |
| Image, published | 4.29 | 82.3 | 0.6 | 8 |
| Image, saved segmented (≤ 10 MiB) | 5.38 | 82.3 | 1.3 | 6 |
| Image, saved media-out | 9.25 | 82.2 | 8.4 | 6 |
| Text, received | 1.30 | 81.2 | 0.0 | 4 |
| Text, published (= saved) | 29.4 | 78.3 | 3.6 | 4 |

The image 12 and 16 media-out points follow a failed segmented attempt. The text slope uses the 199.0 MiB run.

## What this says about the four constants

Current values: refusal ceiling 435.2 MiB − 8 MiB stack − 64 MiB = `DECODE_BUDGET_BYTES` 363.2 MiB; `SOURCE_COPIES` 2; `OUTPUT_COPIES` 2; `typed_output_ceiling = min(max(32 MiB, 4 × source), (budget − 2 × source) / 2)`. Nothing was changed.

The guest does not report its typed output bytes, so the two copy counts cannot be separated by measurement. The statements below that need an output size are **inferred**.

- **64 MiB reserve**: too small. The editor holds 81.25 MiB before any document, 73.25 MiB without the stack, which is 9.25 MiB more than the reserve.
- **`SOURCE_COPIES` = 2**: receiving costs 1.30 bytes per source byte. After receiving, source and output copies are not separable.
- **Image files**: taking typed output ≈ source (the samples dominate), the model predicts 4 bytes per source byte at publication; 4.29 was measured. Open fits the model. Saving does not: 5.38 segmented and 9.25 media-out.
- **`OUTPUT_COPIES` = 2 for text**: too low. The refusals put typed output between 5.3 and 7.9 bytes per source byte (more than 32 MiB at 6,371,799 bytes, at most 32 MiB at 4,238,731). The text 4 MiB publication then holds about 3.1 to 5.3 bytes per typed output byte.
- **`typed_output_ceiling`**: its floor of 32 MiB is what refused the text files from 6 MiB up. Raising the output ceiling alone is not safe while each output byte costs more than two.
- **Extrapolation, not measured** (this build stops at 16 MiB): the image fits reach the 512 MiB limit near 100 MiB source for open, 80 MiB for segmented save and 46 MiB for media-out save. Today's ceiling is 100 MiB, so this needs a run on a newer build.

## What failed

1. **A resource name reused across pages for different objects is refused.** With two pages each naming its own image `/Im0`, or its own font `/F1`: `PDF semantic import requires the reference reader for Resources XObject/Name after 1 pages` (`Font/Name` for fonts). Real files do this often. The harness works around it with unique image names and one shared font.
2. **Segmented export fails at 12 and 16 MiB** with `job-session.terminal-fault`; 10 MiB passes. The guest gives no cause. Peak at failure was 137 to 154 MiB, far below the limit. The harness then saves with `media-out`; the shell's Save falls back only on `MediaExportReferenceRequired`, so it would presumably report a failed save (inferred).
3. **`readAppDocumentArchive` fails on every file**: `original-turn.native-return-refused: semantic: UnsupportedOwner: native encoder requires its original construction recipient`. The actor is terminal afterwards, so the harness calls it last. It gives no memory number. Whether the newer host sources or the module cause it was not checked. The shell's Save persists an attached document through this call.
4. **Source ceiling of this build is 16,777,216 bytes** (binary search over the offered extent), not today's 104,857,600. Above it, `createApp` fails with `natural source launch does not match the mounted decoder declaration and extent`.
5. **Text above 32 MiB typed output is refused**: `natural-file decoder retains at least 33567288 output bytes it can no longer release; maximum is 33554432` (6 and 8 MiB). The 12 MiB text file failed earlier with `PDF decoder needs a 1223040-byte backing grant during lift page-capacity after 0 pages`.

## Reading of the numbers (session that owns the size cap)

Computed from the fits above, for image files on the 2026-12-22 build. Extrapolated far beyond the measured 16 MiB (10 MiB for the segmented save).

| Step | Source size at the 435.2 MiB refusal ceiling | at the 512 MiB limit |
|---|---|---|
| open | 82 MiB | 100 MiB |
| segmented save | 66 MiB | 80 MiB |
| media-out save | 38 MiB | 46 MiB |

- **The cap must not be raised on these numbers.** Today's rule admits image files up to about 86 MiB. On this build such a file would be opened close to the limit and could not be saved.
- This build has neither the shared stream bodies nor the shared pixels. Both should lower the slopes. Repeat the run on the next build, and again after the pixel change, before touching the cap.
- Text is the harder case: up to 5.3 bytes held per output byte against the assumed 2. A text file above 8 MiB gets an output ceiling of four times its size, so the rule can admit more than the guest can hold. The factor needs a measurement on the current build.
- Failure 1 (reused resource names) does not exist in today's sources: the import test binary of 2026-12-23 11:01 opened one file with two different `/Im0` and one with two different `/F1`, both equal to the cold decode (`a_corpus_opens_like_a_cold_decode`, files in `🗑️generated/large-files/same-name`).
- Failures 2 and 3 were seen with newer host sources on an older module. They need a check on the next build before anyone acts on them.
