# Wide test run: demand per 10 minutes

Driver: `cache-hits-wide-run-drive.py`, `--on=any`, 1536 MB, 4 files a batch. Files without a verdict are not counted.

| from | batches | files run remotely | by worker | refused, most often |
| --- | --- | --- | --- | --- |
| 00:10 | 6 | 0 |  | 3x no-idle-machine; 3x g1-m03 excluded by absent; 2x g1-m02 refused after accepting, by memory: The machine has no headroom: memory; 1x g1-m16 excluded by memory: 855 of 1536 MB |
| 00:20 | 5 | 0 |  | 2x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 2x no-idle-machine; 1x g1-m16 excluded by memory: 1107 of 1536 MB; 1x g1-m02 refused after accepting, by memory: The machine has no headroom: memory |
| 00:30 | 5 | 0 |  | 2x no-idle-machine; 1x g1-m07 refused after accepting, by queue-order: The machine has no headroom: que; 1x g1-m03 excluded by absent; 1x g1-m08 excluded by absent |
| 00:40 | 8 | 8 | m21 4, m07 4 | 4x no-idle-machine; 1x g1-m21 refused after accepting, by memory: The machine has no headroom: memory; 1x g1-m11 refused after accepting, by memory: The machine has no headroom: memory; 1x g1-m15 refused after accepting, by memory: The machine has no headroom: memory |
| 00:50 | 7 | 0 |  | 2x no-idle-machine; 1x g1-m07 refused after accepting, by memory: The machine has no headroom: memory; 1x g1-m15 refused after accepting, by memory: The machine has no headroom: memory |
| 01:00 | 19 | 4 | m07 4 | 6x g1-m03 excluded by absent; 4x g1-m02 refused after accepting, by memory: The machine has no headroom: memory; 4x no-idle-machine; 2x g1-m16 excluded by memory: 1491 of 1536 MB |
| 01:10 | 13 | 8 | m21 4, m02 4 | 9x no-idle-machine; 7x g1-m03 excluded by absent; 3x g1-m08 excluded by absent; 3x g1-m02 excluded by cooling |
| 01:20 | 15 | 12 | m02 8, m21 4 | 9x no-idle-machine; 4x g1-m03 excluded by absent; 2x g1-m07 refused after accepting, by queue-order: The machine has no headroom: que; 1x g1-m02 excluded by memory: 936 of 1536 MB |
| 01:30 | 8 | 0 |  | 4x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 4x queue-timeout; 2x g1-m03 excluded by absent; 2x no-idle-machine |
| 01:40 | 10 | 12 | m21 8, m15 4 | 7x no-idle-machine; 6x queue-timeout; 3x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 2x g1-m03 excluded by absent |
| 01:50 | 12 | 4 | m21 4 | 8x queue-timeout; 4x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 4x g1-m03 excluded by absent; 2x g1-m15 excluded by cooling |
| 02:00 | 8 | 4 | m21 4 | 5x g1-m03 excluded by absent; 4x g1-m08 excluded by absent; 2x g1-m16 refused after accepting, by memory: The machine has no headroom: memory; 2x g1-m02 excluded by memory: 0 of 1536 MB |
| 02:10 | 11 | 28 | m21 20, m07 8 | 7x g1-m03 excluded by absent; 4x g1-m16 refused after accepting, by memory: The machine has no headroom: memory; 4x g1-m02 excluded by memory: 0 of 1536 MB; 2x g1-m02 excluded by memory: 55 of 1536 MB |
| 02:20 | 20 | 28 | m07 28 | 11x queue-timeout; 8x g1-m03 excluded by absent; 6x g1-m02 excluded by memory: 0 of 1536 MB; 6x no-idle-machine |
| 02:30 | 24 | 4 | m07 4 | 25x no-idle-machine; 12x queue-timeout; 6x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 3x g1-m07 refused after accepting, by memory: The machine has no headroom: memory |
| 02:40 | 14 | 4 | m07 4 | 9x no-idle-machine; 8x queue-timeout; 5x g1-m03 excluded by absent; 2x g1-m11 refused after accepting, by memory: The machine has no headroom: memory |
| 02:50 | 10 | 8 | m07 8 | 5x no-idle-machine; 5x g1-m03 excluded by absent; 3x queue-timeout; 2x g1-m02 refused after accepting, by memory: The machine has no headroom: memory |
