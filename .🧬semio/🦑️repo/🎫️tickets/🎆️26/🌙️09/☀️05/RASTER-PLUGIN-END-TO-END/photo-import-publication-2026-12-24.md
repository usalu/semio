# Photo import: the publication phase (raster-colour, 2026-12-24)

## Measured (binary 0903, l1 code, native debug, `[unit]` lines up to the import's end)
| image | decoded RGBA | publishing units | items | copied bytes |
|---|---|---|---|---|
| noise 100² | 40 KB | 130 | 3,447 | 0.96 MB |
| noise 250² | 250 KB | 141 | 4,861 | 2.85 MB |
| flat 512² | 1.05 MB | 217 | 10,306 | 10.08 MB |

Fit: **copied ≈ 0.6 MB + 9 × decoded RGBA bytes**, items ≈ 3,200 + 6.8 per decoded KB. The file size does not matter. Publishing copies the raw pixels about nine times.

## What bounds a turn
The turn's 1,024 items or 1 MiB copy (`preparation`), whichever ends first; units of ~1,040,000 bytes and of ~1,017 items both occur. No host round trip per item. A single unit is bounded only by the grant (up to 24 ms in this debug build), and the loop checks the 4 ms wall between units (`📬️publication/🏃️mounted-run-and-pump/🦀️.rs`).

## Extrapolated turns (lower bound: max(items / 1,024, bytes / 1 MiB))
| image | decoded | publication turns | decode turns today | decode turns with `worker-turn-budget.patch` |
|---|---|---|---|---|
| 1000² PNG | 4 MB | ~35–60 | ~3,700 | ≥ 60 (item cap), wall may add |
| 3000² PNG | 36 MB | ~310–500 | ~33,000 | ≥ 540 |
| 12 MP JPEG | 48 MB | ~410–650 | ≥ 30,000 (low confidence) | not modelled |

Today publication is about 1 % of the turns. After the patch it is about the same size as decoding, not clearly the largest. Turn counts beyond the three measured images are extrapolations.

## Design note for l3 (no patch)
- The lever is the number of copies, not the turn budget: nine copies of 48 MB are ~430 MB of copying for one photo. Each full-image pass removed saves ~1/9.
- Target: the edit names tile blobs by hash; pixels are written once into tiles and never travel inside the mutation, the envelope or the history entry. l3 moved the photo into tiles; whether its publication still copies the pixels was NOT checked. Measure it with the same switch (`SEMIO_STROKE_TRACE=1`) on the first l3 test build.
- Which units do the nine passes was not identified: the trace names the stage, not the step. A step name in that line (`[unit] … stage=Publishing`) would show it.
- Lending a publication turn several `preparation` units (as the patch does for the worker) is possible but not small: the unit receives the turn's whole remainder today, so it would need its own per-unit cap first.
