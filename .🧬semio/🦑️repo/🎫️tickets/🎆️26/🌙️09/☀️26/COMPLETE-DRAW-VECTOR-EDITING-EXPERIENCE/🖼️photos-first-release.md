# 🖼️ A 12-megapixel phone photo in the first release (2026-12-24)

Read from code only; nothing below was measured. **Failures first:** a 12 MP photo cannot work today. It is decoded completely and its edit is then refused. `picture-asset` cannot be in the second build.

## 1. After decoding (4000 × 3000 = 12 M pixels, samples kept in the document)

A sample is `[r,g,b,255]`, about 16 bytes in compact JSON and about 80 in the pretty JSON export. So the photo is 48 MB raw, about 190 MB in its edit and near 1 GB as a JSON export.

| Place | Limit in code | Pixels that fit | 12 MP | Told? |
| --- | --- | --- | --- | --- |
| The edit (first hit) | canonical edit 64 MiB (`CANONICAL_EDIT_MAXIMUM_BYTES`) | ≈ 4 M | refused | `sync.edit-too-large`, EN and DE, but it speaks of syncing: wrong words for a local drawing. **Measure** that publication reaches this refusal. |
| Undo / redo | inverse is only the asset id; redo keeps the whole forward edit | – | never gets there | |
| Save file (archive) | 80 MiB | ≈ 5 M in one edit | refused | **measure** |
| Browser store | quota of the browser; 48 MB in memory plus the history row | ? | ? | **measure** (`HISTORY_ROW_BYTES` counts layers, not assets) |
| JSON export | 24 MiB per download (`EXPORT_DOWNLOAD_BYTES`) | ≈ 0.3 M | refused | export notice |
| JSON import of that export | 16 MiB (`MAX_SOURCE_BYTES`) | ≈ 0.2 M | refused | `drawing.import.size` |
| SVG / PDF export | the picture is encoded again (PNG, at most 64 MiB); file ≤ 24 MiB | ≈ 8 M for a photo (estimate) | likely refused | **measure** |
| PNG / JPEG export | painted in bands, side ≤ 16,384 | 16 M | fits | |
| Screen | the scene re-encodes the samples as a data URI | ? | ? | **measure** time and memory |
| Shared document (hub) | atomic edit group 8 MiB | ≈ 0.5 M | refused | not in the static site |
| Time | one item per sample through admission, digest and painting | ? | ? | **measure**; the host's stall watch ends a turn after 10 minutes |

Camera files are also turned by EXIF: fixed in build 1.

## 2. `picture-asset` (original bytes plus tiles): what is missing

The list itself says: after its 47 edits neither Rust nor TypeScript of draw builds. Nothing was compiled. In order:

1. Blob transfer must carry byte files (it walks image trees only). The raster worker owns it. **Blocks everything.**
2. Producers: import, document import and clipboard run `PictureAdmissionJob` and write chunks and root before the edit.
3. Readers: per-client cache, tiles job, preview and placeholder on the canvas.
4. Every consumer of `samples`: snapshot and diff, fill sampling, scene and raster, trace, knife, vectors, SQLite, PDF and EPS export, SVG import, clipboard, the host arena and its digest.
5. Old documents refused with a sentence; 19 JSON fixtures and 44 test files.
6. First compile and test run of all of it.

Keeping "the original bytes only" saves nothing of steps 1, 3, 4, 5 and 6: the document still changes its asset record and every reader of it.

## 3. Decided for the second build: reduce on import and say so

**Correction to the first version of this page:** the JSON export is pretty-printed, one number per line, about 80 bytes per pixel, not 16. The limit proposed there (786,432 pixels) would have exported to about 63 MB and been refused.

**One picture is stored with at most 900,000 pixels** (a 4000 × 3000 photo becomes 1095 × 821), averaged down, with a sentence in EN and DE naming both sizes. To make that safe the list also writes JSON compact once a drawing carries pictures, and refuses a JSON export above the 16 MiB that a JSON import reads.

| Way | One picture, 900,000 pixels | Limit |
| --- | --- | --- |
| Edit | ≤ 16 MB | 64 MiB |
| Save (archive) | ≤ 16 MB plus the drawing | 80 MiB |
| Reopen from the browser store | browser quota | **measure** |
| JSON export and import | ≤ 16.2 MB plus the drawing (18 bytes a pixel at most) | 16 MiB; the drawing may use about 0.5 MB beside the picture |
| SVG, PDF | a few MB | 24 MiB |
| PNG export | painted in bands | side ≤ 16,384 |

Two such pictures are at least 21.6 MB (12 bytes a pixel at least), so their JSON export always refuses, with a sentence that names the archive and removing a picture. A drawing with one picture and more than about 0.5 MB of vectors can refuse too. `sync.edit-too-large` no longer speaks of syncing or sharing. All of this is read from code and **not measured**; publishing 900,000 samples has never run.

## 4. A shorter way to sharp photos: keep the original file bytes in the document

Asset `{width, height, mediaType, data}`: `data` is the original PNG or JPEG (metadata removed, as `picture-asset` does) in base64. Pixels are decoded on demand and cached by content hash. No blob transfer, so no hub work.

- **Sizes:** a 5 MB photo is 6.7 MB in the edit and in JSON. Two fit a JSON export, three do not. The edit limit (64 MiB) is far away.
- **Changes:** asset type and its schema files; codec, SQLite and diff rows; admission becomes a header check (the job exists); one cached `pixels(asset)` decode job; every reader of `samples` (66 production files mention samples, some of them curve samples; 69 test and fixture files). Screen, SVG and PDF can use the file bytes directly and become cheaper; PDF and SVG must apply the EXIF turn as a transform. PNG export, trace and pattern fill need the decoded 48 MB, which must be **measured** against the worker's memory.
- **Time (estimate, weak):** my own editing 3 to 5 hours, plus native compile and test rounds, each of which took 30 minutes or more today. Not in the second build.
- **Fit:** it is the first stage of `picture-asset`, not throwaway. Its record is `{width, height, root, byteSize, mediaType}`; later `data` is replaced by the hash and size of the same bytes. The reader work (steps 4 and 5 above) is done once. Only the `data` field and its base64 rows are thrown away.
- **What becomes permanent:** what the first release writes is what people's documents and their **histories** contain. The store is event sourced, so old `importImageAsset` edits stay in every saved drawing.
- **Upgrade later:** samples → bytes means encoding a PNG (lossless, but a reduced picture stays reduced). `data` → `root` means hash, store the blob, rewrite the record. Either one must rewrite the edits in the history or keep a decoder for the old edit. The repository rules forbid migrations and compatibility layers, so after the first release this needs an explicit exception, or old drawings stop opening.

## 5. Recommendation

`photo-reduce` for the second build (decided). If the release date allows, do the original-bytes stage before anyone outside has saved drawings with pictures: that avoids the one upgrade of stored pictures that is otherwise certain.

List: `🧾️edits/photo-reduce.json`. Not compiled, typechecked or run; `check-all-plans.py --all` exits 0 with it (12:27).
