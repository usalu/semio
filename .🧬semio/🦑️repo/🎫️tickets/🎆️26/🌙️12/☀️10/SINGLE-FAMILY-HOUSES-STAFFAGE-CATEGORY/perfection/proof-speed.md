# Volume proof speed

**Usable now.** `bun r3-validate.ts --file <doc> --volumes` runs the faster code, no flags changed.

| run | before | after |
| --- | --- | --- |
| `r3-validate --volumes`, slope-cantilever-house | 431 s wall, 329 CPU s, 1.58 GB | 55 s wall, 55 CPU s, 0.92 GB |
| `checkVolumes` alone, same house | 126 s wall, 72 CPU s, 1.49 GB | 28 s wall, 30 CPU s, 0.89 GB |
| `r3-validate --volumes`, garden-veranda-house | did not survive the memory warden | 66 s wall, 62 CPU s, 1.55 GB |
| `r3-validate --volumes`, cafe-chair (broken copy) | 16 s | 7 s |

Tip for the inner loop: `--no-print` skips the print checks.

## Changes

- `🗂️catalog/🧊️volumes`: band volumes on run lists instead of a voxel grid; broad phase before inside tests; flood fills whole boxes of cells at once; finer scales are released after their cross-scale comparison; allocation-free inner loops.
- `🖨️representation/📐️measure` (about 85 % of the old run): feature widths remembered by their exact inputs, early exits included (two thirds of all calls repeat across poses); thresholded distance tests without a full transform; piece removal on row runs; cropped rasters; faster inner distances.

## Proof of equal findings

- Byte-equal `checkVolumes` measurements and findings, old against new: slope, garden, cafe-chair, red-fox and broken copies (gap, area, copied) that trigger the slow rules.
- Byte-equal `r3-validate --volumes --json`: slope, cafe-chair-gap, red-fox-area.
- Byte-equal `measureSuitability`: slope, garden-veranda-house-area, cafe-chair and red-fox copies; 1500 random shapes against the old measure module.

## Tests

- `volumes-rules` 41/41, `volumes-connected` 15/15, `volumes-flood` 9/9, `volumes-thermal` 5/5, `feature-width` 5/5 subject scenarios pass. `repo test-file` still reports these files failed: the locked Python environment of the oracle is not synchronized (`repo dependencies ensure`), so no parity was compared.
- `export-performance`: 13/14 subject scenarios pass in a private harness. `frames-pinned` (walker-line/0000.svg) fails with the same digest with the old measure module too.
