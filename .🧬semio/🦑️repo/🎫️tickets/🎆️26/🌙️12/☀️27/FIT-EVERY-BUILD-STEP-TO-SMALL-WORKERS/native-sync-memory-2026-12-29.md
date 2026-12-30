# 🧮️ Memory of the native sync (`repo replica run`) per machine

From each machine's own report `v1/origins/<machine>/memory.json`; nothing measured by me. MB. `fseventsd`: "< n" means it is not among the five largest foreign programs, the smallest of which has n.

| Machine | Report of | Memory | Available | Swap used | Native sync | fseventsd |
|---|---|---|---|---|---|---|
| g1-m02 | 06:05:34 | 16384 | 6263 | 391 | 2662 | < 106 |
| g1-m03 | 06:05:35 | 16384 | 6120 | 759 | 2487 | < 115 |
| g1-m06 | 06:05:29 | 16384 | 6387 | 641 | 2008 | < 56 |
| g1-m07 | 06:05:31 | 16384 | 7166 | 1126 | 2438 | < 114 |
| g1-m08 | 06:05:28 | 16384 | 7207 | 478 | 3198 | < 66 |
| g1-m10 | 06:05:25 | 16384 | 4521 | 2002 | 3355 | 5753 |
| g1-m11 | 06:05:30 | 16384 | 8389 | 881 | 2051 | < 108 |
| g1-m14 | 06:05:35 | 16384 | 6957 | 333 | 2885 | < 82 |
| g1-m15 | 06:05:32 | 16384 | 4209 | 1626 | 3436 | < 119 |
| g1-m16 | 06:05:34 | 16384 | 6557 | 2191 | 2818 | < 115 |
| g1-m17 | 06:05:35 | 16384 | 8667 | 965 | 2109 | < 85 |
| g1-m18 | 06:05:27 | 16384 | 6883 | 387 | 2422 | < 74 |
| g1-m20 | 06:05:32 | 16384 | 7031 | 693 | 2058 | < 104 |
| g1-m21 | 06:05:36 | 16384 | 5854 | 1800 | 3336 | < 98 |
| g1-m22 | 06:05:24 | 16384 | 5722 | 1624 | 3189 | < 128 |
| g1-server | 06:05:29 | 32768 | 9030 | 2981 | 3416 | 5803 |

No report within the last two hours: g1-m01 (17.12.), g1-m04 (21.12.), g1-m05 (22.12.), g1-m12 (22.12.), g1-m13 (23.12.), g1-m19 (08.12.).

The values swing: g1-m16 reported 4,268 MB at 05:55 and 2,818 MB at 06:05, g1-m21 3,766 and then 3,336. One report is one moment, not a peak.
