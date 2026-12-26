# Load check (run before every site build)

`python3 -I load-law.py <tree> <output folder> [side …]` rebuilds, from raster-build's finished wasm libraries, only what differs in `<tree>` (the tree needs `hydration-receiving-law-on-l2n.patch`), links `load-law.rs` and runs it with `jco run`. About 4 minutes after a change to the kernel, 15 s after a change to the program only; about 500 MB.

It receives an added image through the Raster cursor, quoted as a document load quotes it, and compares.

## 2026-12-25, l2n of 02:46 (with the depth fix)

| image | turns | time |
| --- | --- | --- |
| 128×128 | 116 | 14 ms |
| 1000×1000 | 1,141 | 11 ms |
| 2048×2048 | 4,468 | 33 ms |

## Where the 4 KiB a turn came from (04:22)
Not record reading: the conversion copied the received pixels into the mutation one 4 KiB page a step (`copy_octets`, raster mutations). With `octet-conversion-runs-on-l2n.patch` (64 KiB a step):

| image | turns before | turns after |
| --- | --- | --- |
| 128×128 | 116 | 101 |
| 1000×1000 | 1,141 | 226 |
| 2048×2048 | 4,468 | 628 |

`chunk-allocation-in-run-on-l2n.patch` changed no count and is not to be applied.

## Not yet shown
The run with the depth fix reversed has not completed (stopped at the 12 GiB disk floor three times), so it is not proven that this check fails on the fault.
