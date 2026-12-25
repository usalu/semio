# Large image import: limits, decision, full solution (2026-12-24)

l2 = `/private/tmp/l2` (built), l3 = `/private/tmp/l3`. `R` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `R/✏️editor`, `I` = `E/🎞️reserved-import/🪜️base64`. Nothing was built; no patch is applied.

## Limits in l2 before the patch

| Limit | Value | Where | Kind |
| --- | --- | --- | --- |
| picker, drop, paste, staged payload, base64 check | 16 MiB file | `E/🎮️commands/📥️import-png/🦀️.rs:7-9`, `E/🔌️app-assembly/🦀️.rs:158-159`, `E/🖥️app/🦀️.rs:562`, `R/🧬️schema/📢️fault-notices/🦀️.rs` | chosen |
| encoded bytes a decoder takes | 64 MiB | `I/🦀️.rs:17` | chosen |
| pixels per decoded image | 16,777,216, side 16,384 | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📜️contract/🦀️.rs:4` | chosen |
| image budget per document | 62,914,560 stored (raw RGBA as base64) = 3/4 archive | `I/📏️image-storage/🦀️.rs:15` | chosen fraction |
| folder archive | edit + 16 MiB = 80 MiB | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs:3` | chosen |
| one edit | 64 MiB - 64 KiB | `…/🏪️store/🎮️one-item/🦀️.rs:23`, `📡️replication/🆔️ids/🦀️.rs:31` | chosen, enforced along the whole path |
| synced operation | 262,144 B | `📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:160` | larger images stay on the device |
| guest linear memory | default 512 MiB; device ceiling desktop 2 GiB, tablet 1 GiB, mobile 512 MiB | `🔨️modules/⏱️trace/🧮️memory/🎚️grant/🧬️schema/🔣️.json` | real limit; no raster declaration of `wantedBytes` found, so 512 MiB assumed |
| archive reopen, decoded snapshot | 448 MiB | `…/🗄️document-archive-load/📥️whole-pack.rs:10` | chosen from 512 MiB |
| single contiguous guest request | 64 KiB (routine paths) | `⏱️trace/🧮️memory/🦀️.rs:75` | real allocator behaviour |

The ceiling 1,536/768/256 MiB named in the task was not found under these names. l3 bounds held decoded pictures at 2,560/1,536 MiB and at grant minus max(grant/4, 256 MiB) (`🔲️pixels/🪣️held-ceiling/🦀️.rs`).

Arithmetic: 4000×3000 is 48,000,000 raw, 64,000,000 stored (over the old budget by 1,085,440); 4032×3024 is 65,028,096 stored. Neither imports before the patch. Two 6 MP images (64,000,000) do not fit either.

## Decided for the next build (l2)

`image-limits-on-l2-2026-12-24.patch`: budget 7/8 of the archive (73,400,320); a per-edit image bound 66,977,792 stored (12,558,336 px), without which 12.57 to 13.76 MP would pass the budget and fail at the edit cap; header read refuses before decoding; both notices corrected (geometry's `raster-image-limit-notice.patch` law is merged in, that patch is superseded); fixtures updated. The notices are literals in another crate, so they are not derived; the law holds them to the fixture, which the constant test holds to the code.

Verified: `bun test` on a scratch mirror of the patched files, 6 pass (header vectors against sharp, budget fixture, notices); `patch --dry-run` on l2 clean. Not verified: every Rust test (no build), memory, saving.

Memory: the largest single import grows from 11.80 to 12.56 MP (+6.5 % over what l2 already admits; +3.4 % for a 4032×3024 photo). Absolute peak was not measured. For 12.2 MP the image alone is 49 MB raw and 65 MB stored, held more than once (snapshot, history, edit text, archive).

Gate (browser): `near-budget-3900x3000.png` import, save, reload, export; then a 12 MP JPEG. Unknown: whether snapshot plus history of one such image fits the 80 MiB archive.

`image-downscale-on-import-ONLY-IF-SAVING-FAILS-2026-12-24.patch` (on top): fits an import to at most 11,796,480 px and says so. If the 3900×3000 file (11.7 MP) already fails to save, this target is too large as well: lower `IMPORT_FIT_PIXELS`. One mounted law needs adapting (patch preamble).

## Rejected for the next build

- Compress the stored form (deflate before base64). content's `photo-12mp-baseline.jpg`, decoded (48,000,000 B): zlib level 6 → base64 13,878,204; level 1 → 17,534,064; fixed-Huffman (the block type of `🔲️pixels/🗜️deflate`, zlib stand-in) → 17,852,336. Synthetic photos; camera noise compresses far worse; random noise is 68,143,280 (fixed) or stored verbatim, so no gain. `rgba8` is stdio's `SemioImageFrame` field, `RasterImagePayload` delegates every codec to it, and the canonical walker borrows text: new stored field, stepped deflate and inflate, TS twin, 161 uses of `.rgba8` in 74 raster files.
- Port l3's tile row alone: l2 has no tile-backed asset; 465 entries differ between the two raster trees, 78 l3 files use tile types.

## Full solution (l3)

Already there: tiled assets (`AddLayerAsset { asset_id, image: stored_line(TiledImageRef), child_id, metadata }`), `ImageStoreJob` (one 64 KiB blob in flight), blob port, IndexedDB pins, hub blob transfer, resident tiles with a budget; images are bounded by the pixel limit alone. Not run here: import, reload, export, second tab. Reuse this row (told to raster-colour, who owns retry and rebase of the publication).

Still whole in memory, to stream for 100 MB files and 50 MP (200 MP per document):
1. Picker: data URL of the whole file, staged into one string (`I/🦀️.rs` ingress). Replace by the file held in the page and read in ranges (`🎯️targets/🧊️wgpu/🛬️picked-files`, ranges to 1 MiB) or the paged original-media ingress (`…/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts`), 64 KiB batches into the guest.
2. Decoder: takes `Vec<u8>` and returns full RGBA. Feed `TileImport::rows` (`R/🚪️io/🧱️tile-import/🦀️.rs:65`) from a paged source: PNG scanlines first, JPEG by MCU rows (progressive needs coefficient storage, about 2 to 3 bytes per pixel), one 128 px tile row resident (16384 × 128 × 4 = 8 MiB).
3. Limits after that: `MAX_FILE_BYTES` 100 MiB or more, `MAXIMUM_ENCODED_BYTES` follows, pixels 67,108,864 (`🔲️pixels/🧱️tiles/🧬️schema/🦀️.rs:12`, already the tile limit); refusal from measured resident budget, not a document constant.
4. PSD 50 to 500 MB: the layered reader must read sections by range; today it receives the whole payload.
5. Guest pin collection is designed, not implemented (`design-blob-collection-2026-12-24.md`); retrying publications must be roots.
