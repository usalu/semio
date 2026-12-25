# Wide test run: demand per 10 minutes

Driver: `cache-hits-wide-run-drive.py`, `--on=any`, 1536 MB, 4 files a batch. Files without a verdict are not counted.

| from | batches | files run remotely | by worker | refused, most often |
| --- | --- | --- | --- | --- |
| 03:50 | 1 | 0 |  |  |
| 04:00 | 8 | 12 | m07 12 | 5x no-idle-machine; 4x g1-m03 excluded by absent; 3x g1-m08 excluded by absent; 2x g1-m10 excluded by absent |
| 04:10 | 20 | 12 | m07 12 | 12x g1-m11 refused after accepting, by queue-order: The machine has no headroom: que; 10x no-idle-machine; 7x g1-m07 refused after accepting, by memory: The machine has no headroom: memory; 4x queue-timeout |
| 04:20 | 10 | 0 |  | 4x no-idle-machine; 3x g1-m03 excluded by absent; 3x g1-m08 excluded by absent; 2x g1-m11 excluded by cooling |
| 04:30 | 1 | 0 |  | 1x g1-m11 refused after accepting, by queue-order: The machine has no headroom: que; 1x no-idle-machine |
| 04:40 | 2 | 0 |  | 2x g1-m03 excluded by absent; 1x g1-m15 excluded by memory: 1400 of 1536 MB; 1x g1-m11 refused after accepting, by queue-order: The machine has no headroom: que; 1x g1-m08 excluded by absent |
| 04:50 | 7 | 0 |  | 2x queue-timeout; 2x g1-m03 excluded by absent; 1x g1-m15 excluded by memory: 1375 of 1536 MB; 1x g1-m21 refused after accepting, by memory: The machine has no headroom: memory |
| 05:00 | 22 | 32 | m07 12, m02 8, m21 8, m11 4 | 11x no-idle-machine; 10x g1-m07 refused after accepting, by memory: The machine has no headroom: memory; 5x g1-m11 refused after accepting, by memory: The machine has no headroom: memory; 4x g1-m03 excluded by absent |
| 05:10 | 20 | 8 | m02 4, m07 4 | 10x g1-m03 excluded by absent; 9x g1-m08 excluded by absent; 9x g1-m10 excluded by absent; 7x g1-m13 excluded by absent |
| 05:20 | 17 | 16 | m02 12, m07 4 | 9x g1-m07 refused after accepting, by memory: The machine has no headroom: memory; 7x g1-m03 excluded by absent; 5x queue-timeout; 5x no-idle-machine |
| 05:30 | 29 | 20 | m02 20 | 13x no-idle-machine; 10x g1-m07 refused after accepting, by memory: The machine has no headroom: memory; 10x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 9x g1-m02 refused after accepting, by memory: The machine has no headroom: memory |
| 05:40 | 41 | 32 | m07 32 | 9x no-idle-machine; 6x g1-m16 refused after accepting, by memory: The machine has no headroom: memory; 5x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 5x g1-m02 refused after accepting, by memory: The machine has no headroom: memory |
| 05:50 | 43 | 8 | m21 4, m07 4 | 22x no-idle-machine; 5x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 4x g1-m02 refused after accepting, by memory: The machine has no headroom: memory; 3x g1-m02 excluded by cooling |
| 06:00 | 27 | 12 | m11 4, m21 4, m02 4 | 7x queue-timeout; 3x no-idle-machine; 3x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 2x g1-m02 excluded by memory: 1093 of 1536 MB |
| 06:10 | 33 | 52 | m07 24, m02 16, m21 12 | 15x queue-timeout; 9x g1-m03 excluded by absent; 8x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 8x g1-m02 refused after accepting, by memory: The machine has no headroom: memory |
| 06:20 | 31 | 36 | m02 12, m21 12, m11 12 | 12x g1-m15 refused after accepting, by memory: The machine has no headroom: memory; 11x no-idle-machine; 11x queue-timeout; 7x g1-m02 refused after accepting, by memory: The machine has no headroom: memory |
| 06:30 | 36 | 72 | m02 36, m21 20, m07 16 | 9x queue-timeout; 7x g1-m02 refused after accepting, by memory: The machine has no headroom: memory; 6x no-idle-machine; 5x g1-m03 excluded by absent |
| 06:40 | 41 | 46 | m11 18, m21 16, m07 8, m02 4 | 16x g1-m03 excluded by absent; 12x queue-timeout; 10x g1-m08 excluded by absent; 6x g1-m21 refused after accepting, by memory: The machine has no headroom: memory |
| 06:50 | 33 | 20 | m02 14, m21 4, m07 2 | 11x queue-timeout; 9x g1-m21 refused after accepting, by memory: The machine has no headroom: memory; 8x no-idle-machine; 6x g1-m16 refused after accepting, by memory: The machine has no headroom: memory |
| 07:00 | 50 | 42 | m02 22, m11 10, m21 8, m07 2 | 23x queue-timeout; 4x g1-m02 refused after accepting, by memory: The machine has no headroom: memory; 3x g1-m07 refused after accepting, by memory: The machine has no headroom: memory; 3x g1-m02 refused after accepting, by queue-order: The machine has no headroom: que |
| 07:10 | 44 | 16 | m21 12, m11 2, m07 2 | 13x g1-m21 refused after accepting, by memory: The machine has no headroom: memory; 9x queue-timeout; 6x g1-m02 refused after accepting, by memory: The machine has no headroom: memory; 2x g1-m16 refused after accepting, by memory: The machine has no headroom: memory |
| 07:20 | 34 | 2 | m21 2 | 12x queue-timeout; 11x g1-m21 refused after accepting, by memory: The machine has no headroom: memory; 4x g1-m02 refused after accepting, by memory: The machine has no headroom: memory; 3x no-idle-machine |
| 07:30 | 28 | 4 | m21 4 | 11x g1-m21 refused after accepting, by memory: The machine has no headroom: memory; 6x g1-m03 excluded by absent; 6x no-idle-machine; 5x g1-m02 refused after accepting, by memory: The machine has no headroom: memory |

## Files

443 of 1117 with a result: 442 passed, 1 no-result.

Not passed:

- no-result: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️watchdog/🧪️tests/⚖️cancel-first/🟦️.ts` (l4)
