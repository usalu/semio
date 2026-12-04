# Dashboard First Useful Fleet Frame

Opening Fleet over a large retained observation formatted every worker’s charts and gauges before the first viewport could appear. The row cache skipped repeated formatting during ordinary cursor motion. An accepted new observation still invalidated every row at once. The Tasks pane and daemon launch handshake were measured separately to distinguish this cost from connecting and starting a process.

The terminal now projects the complete ordered, filtered worker identities and formats each worker only when a viewport reaches it. Selection restoration and End navigation operate on the full ordered list. Visible labels are retained for the observation revision. A replacement observation invalidates those labels, including when its timestamp matches a previous observation. The source and its saved/unavailable age remain as reported by the existing daemon. Visible status and dimming use the same worker lookup as chart formatting.

The headless PTY scenario combines 384 retained worker origins with two 16-point series per origin, 128 retained task headers, and a real fixture process. It waits separately for the first interactive screen, recovered Tasks list, and first meaningful Fleet frame. It opens the launcher next to Fleet, starts the actual process, verifies its running identity, cancels and matches that exact session and start time, then filters Tasks by the same session and sees the localized exit 23. The two independent terminal implementations are portable-pty and vt100. The neutral corpus passed Ajv, and SQLite independently reproduced the origin order, chart cardinality, and first and last worker slices. The native law asserts every identity is available at first paint, at most one viewport of worker rows has formatted text, and End materializes the last worker. [Paired PTY runs](🗑️generated/dash-lat/paired-final.log) · [Independent schema and SQLite](🗑️generated/dash-lat/independent-scoped.log) · [Native laws](🗑️generated/dashboard-visible-worker-laws.log)

Three alternating macOS pairs yielded the following medians in milliseconds. Each pair repeats both languages. The screen oracle polls at up to 40 ms intervals, and key sequences include human key spacing.

| Observation | English before | English after | German before | German after |
|---|---:|---:|---:|---:|
| First interactive frame | 52.8 | 48.5 | 53.1 | 48.3 |
| First retained Tasks list | 103.3 | 99.1 | 97.6 | 98.2 |
| First useful Fleet frame | 143.0 | 100.4 | 141.7 | 96.9 |
| Launch acknowledgement and visible process output | 109.0 | 148.3 | 106.8 | 110.5 |
| Exact stop receipt | 90.7 | 97.3 | 100.1 | 94.1 |
| Switch to Tasks, filter and see terminal status | 191.2 | 193.9 | 180.3 | 186.5 |

The first fleet frame improved by about 30% in English and 32% in German. An initial three pairs, taken before timing the stop receipt independently from the following Tasks filter, put the same Fleet measurement at 140.8→101.0 ms in English and 150.7→95.9 ms in German. Launch times were more variable in the final series under shared host load. The change addresses the worker formatting path and gives no measured acceleration claim for process start or list refresh. This is a retained observation fixture with explicit age and short store unavailability; live WAN observation latency is outside the measurement.

The previous native macOS standalone executable SHA-256 was `03fba69c442ce6ce43fcaf2edf7d80c69e1217f7c453156c042d7cfc512df44c` and the updated executable was `514278dbbeb5c47321dad37fb1a935a123eddd6acec21c530c3e1094199b9b6b`. Both are development-profile builds. The updated PTY driver was `12393be3d4c6b273d22f90047d884d1d826509bf35404d5f01cbcb5644661a1b`. No interactive public dashboard command was invoked. Linux and Windows results from prior dashboard tickets do not attest this exact renderer revision.

All 119 native terminal laws and all 53 macOS PTY trajectories passed. The full PTY suite completed in 88.13 seconds with the current stable Repo as the isolated child. The initial full run used a retired child and failed only the native Test File preview because its private fixture has no script implementation; the stable child passed that preview independently in English and German and in the full rerun. A separately attempted broad Bun run exposed runner setup and scenario-name drift outside the worker change. The two scoped Ajv and SQLite checks passed with 52 assertions. [Full PTY rerun](🗑️generated/dash-lat/all-journeys-stable.log) · [Native preview](🗑️generated/dash-lat/native-preview.log)
