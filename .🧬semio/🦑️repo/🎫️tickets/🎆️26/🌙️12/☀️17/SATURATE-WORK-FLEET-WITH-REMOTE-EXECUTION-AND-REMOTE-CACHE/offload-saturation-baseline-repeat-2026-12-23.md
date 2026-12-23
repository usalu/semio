# Fleet-only baseline repeated after missing-tool and the pass cut

Same driver, same first list (`offload-saturation-stage-files.txt`), the local test port refuses, so no test file ran on the hub.
Figures: `python3 offload-saturation-baseline-compare.py`. Each window counts from the start of its run.

| | 09:28, 30 min, width 4 | 12:47, 30 min, width 4 | 13:17, 15 min, width 8 |
|---|---|---|---|
| requests (files) | 219 (120) | 108 (71) | 124 (80) |
| passes | 5 | 36 | 40 |
| red test files | 1 | 13 | 12 |
| infrastructure | 20 | 3 | 6 |
| declined | 193 (88 %) | 56 (52 %) | 66 (53 %) |
| - handed back twice, no headroom | 37 | 34 | 39 |
| - no headroom | 16 | 9 | 8 |
| - no Ready machine | 78 | 1 | 3 |
| - no compatible worker | 58 | 10 | 16 |
| - queue timeout | 4 | 2 | 0 |
| executing units mean / max | 10.4 / 20 | 5.7 / 12 | 10.3 / 16 |
| serving workers min-max | 2-16 | 1-16 | 14-16 |

Scheduler refusal counter deltas (a different count: per placement attempt, all requesters):

| | 09:28 | 12:47 | 13:17 |
|---|---|---|---|
| memory | 216 | 100 | 206 |
| replica-behind | 83 | 65 | 65 |
| not-ready | 85 | 35 | 56 |
| queue-order | 38 | 38 | 30 |

## Reading it

- Passes per 30 minutes went from 5 to 36, and 40 more came in 15 minutes at width 8. Jobs declined for lack of room are now almost the whole of the declines.
- No result said a pinned tool is missing.
- No worker fell below 9 GB (lowest 11.5 GB, g1-m01) and the hub stayed above 28 GiB (lowest 32.9). Single workers reached memory `danger` and were left out while it lasted.
- Width 8 doubled executing units without raising the declined share. The next step up is worth trying.

## Red tests

The 13 and 12 red files are almost all in `⚡️caching/🦀️cargo/🗃️unit-cache` (one in `🌐️remote-cache/💾️store`), with real assertion lines, on several workers.
None of them was red this morning because this morning's runs never reached them. Their cause was not examined.

## Unequal conditions

- On the hub during the first window: landings of lock-dependents, a stage test and the landing of compress (type checks), and two accidental test runs of mine (a shell glob reached repository tests through `node_modules`, about 12:34-13:00).
- Hub load average at 13:17: 29 (5 min 29, 15 min 33). Agent load was not measured apart from that.
- The install of new code (missing-tool 12:42) re-promoted the workers: serving fell to 1 for a few minutes in the first window. The morning had similar dips.
- The first run answers files judged earlier from the ledger, so the three windows do not ask for an identical set of files.
