# Note WASIP2 source recheck

The production readRustSourceClosureV1 and rustSourceCountsV1 readers were rerun against the seven previously near-bound live library roots using normalized target_arch=wasm32, target_os=wasi, target_env=p2, target_family=wasm and target_pointer_width=32. The listed feature sets are the union of each manifest's declared features, not a reconstruction of Cargo's exact Note feature resolution.

| Owner | Features | Files | Bytes | Active lines |
| --- | --- | ---: | ---: | ---: |
| replication-history | testkit | 16 | 260353 | 2856 |
| store-engine | replay-census, history-limit | 12 | 261360 | 3574 |
| store-document | none | 16 | 259164 | 3506 |
| instance-jobs | artifact-app-testing | 15 | 243457 | 2466 |
| typed-operations | artifact-app-testing | 14 | 259996 | 2643 |
| os-channel | testkit | 21 | 236483 | 3981 |
| brep-tessellation | none | 12 | 202055 | 3966 |

All seven matched the previous measurements and reported no missing inputs (20261228T040935707Z-75060-5289kt). These counts fit the previously reported 262144-byte, 32-file, 4000-line ceilings; engine retains only 784 bytes of byte headroom, and channel retains 19 active lines. The first attempted probe used quoted cfg values and is invalid for this reader; only the normalized unquoted run above is evidence.

The exact previously failing immutable cut 1018634ea95f and current live store-engine were also read with feature=replay-census only (20261228T040956060Z-76178-4hv716). The cut remains 262522 bytes in 12 files, 378 over the limit; current live is 261360 bytes in 12 files, 784 under, with no missing inputs in either. This reproduces the observed source-admission failure and shows it is not present in the measured live closure.

These are seven bounded probes, not a complete Note package graph, Cargo feature-resolution proof, generated-owner accounting, snapshot capture, or compiler admission. No production source, compiler, or peer custody was changed.
