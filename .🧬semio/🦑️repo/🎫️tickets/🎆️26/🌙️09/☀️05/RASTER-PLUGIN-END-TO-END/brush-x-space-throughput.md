# Brush Stroke X-Space Candidate Strategy

The 6173 cap probe publishes correct sampled pixels and an Artifact, but its 2,048-point stream reaches the shell's 30-second completion-unconfirmed limit. The first changed artifact appeared 19.193 seconds after release. These observations do not locate the time in raster computation: guest scheduling, preview publication, image processing, continuation, and host receipt completion also need measurement.

The existing `StrokeSweep` in `🧰️framework/🔨️modules/🔲️pixels/✍️editing/🦀️.rs` filters segments by row and scans candidates for each pixel, stopping once coverage reaches one. Its segment coverage already has a cheap x/y bounding check. A possible further refinement is a reusable candidate list for each small horizontal tile: scan row candidates in their original order, retaining every segment whose radius-expanded x interval intersects the tile's pixel-center interval, then use that list for each pixel in the tile. The conservative inclusive bounds and unchanged candidate order preserve coverage and single-application compositing, including soft edges, erasing, and selection. Avoid assuming that the extra list pays for itself on every workload.

The ticket's `brush-x-tiling-estimate.ts` models the first actual 2,048-point stream from `.cache/f/runs/20261213T061108953Z-94639-gmnhfy/output.log`; it compares all resulting coverage pixels across tile widths, including partial hardness. This is a standalone model, not a Rust or guest benchmark. Run receipt: `20261213T071402911Z-51617-735y2a`.

| Size / hardness | Existing row + pixel segment checks | Tile width | Row + bin + pixel segment checks | Additional bin writes |
| --- | ---: | ---: | ---: | ---: |
| 24 / 1 | 779,760 | 32 | 577,862 | 80,320 |
| 24 / 0.35 | 3,667,298 | 16 | 1,831,065 | 119,240 |
| 3 / 1 | 195,182 | 32 | 178,999 | 6,604 |
| 3 / 0.35 | 404,485 | 16 | 232,391 | 7,012 |

Counts are not equal-cost CPU operations and exclude allocation, list initialization, and other work. In particular, default hard-brush improvement is modest after bin writes, and narrow tiles can cost more on small brushes. The probe's coverage matches do not establish full composited pixel parity or a wall-clock benefit.

If measurements justify implementation, admit and account for a bounded reusable candidate buffer, charge both filtering and list writes against the existing work and copy grants, retain tile construction and pixel progress across yields, preserve row/column and candidate order, and keep cancellation checks bounded. Tests should compare full pixels against the existing independent oracle across hard and soft alpha, boundaries, and erase/selection, including small work/write grants and cancellation or resumption during bin construction and pixel evaluation. No production change is proposed before a stage-level receipt separates stroke row/segment work from decoding, compositing, encoding, scheduling, publication, and host terminal delay.
