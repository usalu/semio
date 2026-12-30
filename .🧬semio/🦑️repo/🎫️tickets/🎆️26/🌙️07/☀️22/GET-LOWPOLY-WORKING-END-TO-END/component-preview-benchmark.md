# Lowpoly component preview and camera ownership

The indexed preview benchmark moved 25 vertices in a mesh with 50,176 vertices and 99,458 triangles. Both runs exercised the same production preview and the same bounds queries, using Bun and Three.js on the release machine. This isolates geometry work and does not measure rendered frame rate.

| Measurement | Before | After |
| --- | ---: | ---: |
| Preview initialization | 12.81 ms | 10.11 ms |
| Update median | 7.92 ms | 0.04 ms |
| Update maximum | 19.09 ms | 0.35 ms |
| Bounds query median | 0.28 ms | below measurement resolution |

Baseline run `20261227T061301702Z-66286-egmckz`. Matched retest `20261227T062020092Z-35425-aag8fj`. Three.js independently checks the updated indexed normals, incident contributions, preserved authored normals elsewhere, and restored preview bounds. The preview code precomputes adjacency and updates affected vertices in place. Bounds remain conservative without scanning the full mesh during each drag.

The current shared projection driver imported a missing ownership setter, reproduced by `20261227T062020090Z-35424-wtbek7`. The transient owner now has per-camera lifetime in a weak set, independent of file camera ownership. Transitions that reuse a camera end their ownership when the animation finishes. Mode changes that mount a different camera release their old camera on cleanup.

## GPU update ranges

The React preview now plans dirty ranges once for each cloned geometry. Position ranges use selected slots, normal ranges use incident vertices, and wide-line endpoints share one interleaved buffer update. More than 32 disjoint ranges collapse to a covering interval, bounding driver calls. Cancelled or superseded samples reuse the same address plan and leave the authoritative buffers untouched.

The neutral fixture failed against the previous full-upload code (run `20261227T090951803Z-7301-puw4k8`). All six component-preview tests passed against the new implementation (142 assertions, `20261227T091035206Z-9504-i5ialq`). The independent Three.js WebGL uploader then issued four expected writes through a recording context (48 bytes across the position and shared edge buffers, compared with 1,728 for complete uploads, `20261227T091122437Z-12050-uxyq4y`). The same 50,176-vertex CPU benchmark on the loaded release machine measured 0.09 ms median and 0.39 ms maximum. These are isolated CPU timing and captured API transfer sizes. Browser frame timing and hardware GPU execution remain release checks.

The packaged-site `boot` journey also records first drawn canvas latency, navigation response timing and browser-measured transfer, encoded and decoded bytes in its generated `boot-network.json`. This includes the document and same-origin assets and reports the count of other-origin requests separately, since browser timings cannot reliably expose all cross-origin transfer sizes. The instrumentation and journey registration passed the runner's list check (`20261227T095121651Z-72315-pzv5at`). Network and frame measurements still require the genuine release candidate.
