# SVG Paged Shape Thresholds

The ordinary exact b2f Draw 48 × 48 solid PNG exported a pixel-correct 12,884-byte SVG in 3.408 s. The solid 384 × 384 input PNG was only 1,464 bytes and its portable archive was pixel-correct, but SVG timed out after 90 s. Subsequent ordinary 96, 126 and 128 solid SVG cases succeeded; the 126 and 128 cases finished within 37 s including concurrent setup. These observations distinguish input file compression and raw snapshot-page count from the SVG outcome, but do not distinguish a slow writer from a stuck one.

`SvgWriteJob` phase 21 creates `PagedRasterUriWork` over the authoritative paged raster. Its PNG encoder writes stored DEFLATE blocks rather than preserving the input PNG compression: filtered size is `4*w*h+h`, blocks are 4,096 bytes, PNG length is `filtered + 5*ceil(filtered/4096) + 63`, and URI length is `22 + 4*ceil(png/3)`. These are source-derived predictions for the current writer, not measured downloaded artifact lengths.

| Square pixels | Raw RGBA bytes | Predicted embedded PNG bytes | Predicted data URI bytes | Default sample leaves | PNG byte leaves | URI byte leaves |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 48 | 9,216 | 9,342 | 12,478 | 3 | 3 | 4 |
| 96 | 36,864 | 37,073 | 49,454 | 9 | 10 | 13 |
| 126 | 63,504 | 63,773 | 85,054 | 16 | 16 | 21 |
| 128 | 65,536 | 65,812 | 87,774 | 16 | 17 | 22 |
| 129 | 66,564 | 66,841 | 89,146 | 17 | 17 | 22 |
| 384 | 589,824 | 590,996 | 788,018 | 144 | 145 | 193 |

The default paged list has 4,096-byte payload leaves and fixed fanout 16. Thus the successful 128 case crosses the 65,536-byte, 16-leaf promotion in both PNG and URI byte owners, so that promotion alone is insufficient to explain the 384 timeout. With default `[u8;4]` raster paging, 128 has exactly 16 sample leaves and 129 needs 17; verify the particular mounted source uses that default before attributing a transition. A 129 solid case tests that source-tree distinction while keeping file and image content otherwise comparable. The final SVG page owner is separate: writer `PAGE=3072`, while its default `PagedList<Vec<u8>>` payload leaf fits 170 entries on 64-bit targets (`size_of::<Vec<u8>>()=24`). Its second payload leaf and root promotion occur around 522,240 output bytes. A 313-square URI alone exceeds that threshold; a 312-square URI is below it if document markup stays below 1,910 bytes. Those are probes for later phase 24, not evidence that the stall is there. Record actual pointer width, page contents and markup.

The nested PNG body reads `PagedRasterLease::byte_at` via `samples.get(index/4)` for each byte. URI generation recomputes three paged PNG byte lookups for each base64 output character, even across adjacent positions in the same four-character group. The raw body plus URI accounts for at least 21,742 byte-work units at 48, 153,438 at 128 and 1,378,226 at 384, before header, allocation and framing; 384 versus 128 is about 9×. This is a plausible throughput cost, not a measured time attribution or proof of a fault.

There is a concrete accounting asymmetry: phase 21 calls the child `advance`, consumes its returned receipt, and then falls through to `Ok(true)` even if that child reports default progress and performed zero work. `advance_step` increments writer work by `max(performed, 1)`, and its enclosing `SceneUnit` reports one CPU unit. Such a return can therefore increase writer work without a child byte or allocation advance. The existing page-slot denial path has a similar `Ok(true)` asymmetry. This proves an observable accounting behavior, not that it caused the reported timeout.

The v3 writer diagnostic distinguishes owner/writer yield, outer grant and receipt, quote/admission, scene callback and original effect allocation marker, but it does not expose whether the phase-21 child is in PNG, pending handoff or URI, its position/capacity/tree height, child grant versus `demands(PAGE)`, child receipt or child actual performed-work delta. A diagnostic-only follow-up should capture those only under diagnostics and sample boundedly. Forward progress requires increasing nested PNG/URI cursor or paid backing capacity, not merely increasing the writer's work counter. A fixed child cursor with a repeated quote and smaller offered child currency supports a funding hypothesis; an entered child with repeated default receipt and zero performed work supports the false-progress path; an expired gate or unentered scene callback points outward. Success at 129 and failures only beyond the final-output boundary would favor the later SVG-page branch; failure at 129 with a stalled source lookup would favor the raster-source branch. None of these is established by the current observations.

Read-only source audit; no product edits or builds.
