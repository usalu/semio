# Dashboard Retained Task Filter Benchmark

The maintained terminal-laws fixture drives the real dashboard input event and frame path on 1,000 and 10,000 retained sessions with alternating running and exited status, Unicode labels, and three successive narrowing queries. The neutral corpus records every expected matched session ID; [the independent Python checker and repeat runner](verify-retained-task-filter.py) confirmed all six sets. This is a unit-level timing of event handling and rendering, not a PTY or startup measurement.

Seven sequential samples on the frozen baseline test executable SHA-256 `6ffa8c410f5fc2a212b49c7bb76937ed51d6e6fb0564c12fcdc552dbd9a0d891` and updated executable `e242f52962777154cd0915e52c29c97417b7f7cda2d8785fd7709c02cc74a355` produced the following median microseconds:

| Retained sessions | First query, baseline → updated | Second key, baseline → updated | Third key, baseline → updated |
| --- | ---: | ---: | ---: |
| 1,000 | 1,208 → 1,609 | 1,167 → 268 | 1,169 → 249 |
| 10,000 | 12,147 → 15,409 | 11,718 → 2,140 | 11,664 → 2,115 |

The first query includes cold search-index work and regressed in this measurement; the next two keys reuse it and improved. Samples were measured in sequential groups, not interleaved, under an active shared host. All exact IDs matched in all seven runs of each version. The updated frozen binary passed 122 terminal laws, with one pre-existing ignored test. The first attempted full run lacked the caller-owned test artifact directory and failed fixture setup; the rerun with the required directory passed. [Baseline samples](🗑️generated/task-filter-baseline-samples.json) · [Updated samples](🗑️generated/task-filter-after-samples.json) · [Full laws](🗑️generated/task-filter-after-laws.log)

## Final candidate, alternating pairs

The later candidate test binary SHA-256 `07acbfc6de3bae8b8f9f868475358d8c6368231b5177548c51c611ac61fa831e` was frozen and compared with the same baseline in seven alternating pairs. Median microseconds are below; each row is first query, second key and third key. All exact IDs matched in all 14 runs.

| Retained sessions | Baseline | Final candidate |
| --- | --- | --- |
| 1,000 | 1,391 / 1,335 / 1,319 | 1,036 / 257 / 242 |
| 10,000 | 13,397 / 12,906 / 12,957 | 9,862 / 2,155 / 2,131 |

The first query now improved in this sample, while subsequent keys benefited from the warmed search projection. These are unit-level event/frame measurements on one shared host, not public PTY latency. The frozen candidate passed 122 terminal laws with one ignored, and all 8 label tests, including the neutral interleaved Unicode duplicate-caption case. Focused physical source-boundary checks on both target cfgs accepted terminal at 7 files, 210,672 bytes and 3,391 active lines, and labels at 1 file, 56,001 bytes and 605 active lines; both limits are 32 files, 262,144 bytes and 4,000 lines. These focused checks use the prior unit graph and do not replace a final sealed full-graph audit. One label test source changed during compilation; the resulting frozen label test binary contains and passes its new case. [Raw alternating samples](🗑️generated/task-filter-final-paired.json) · [Terminal laws](🗑️generated/task-filter-final-laws.log) · [Label tests](🗑️generated/task-label-final-laws.log)
