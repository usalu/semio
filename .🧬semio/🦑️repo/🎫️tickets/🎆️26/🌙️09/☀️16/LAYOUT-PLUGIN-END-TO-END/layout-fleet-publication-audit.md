# Layout Fleet Publication Audit

Observed 2026-12-06 10:42 UTC. Outer receipt `20261206T083710754Z-37245-9lfufq`, requested source cut `56be01b39975`.

- Outer run metadata still says running, PID 37245, browser facet with snapshot sources and published emitter ed7d2b65783aaca0. Fleet runs reports the command running for 2.1 hours.
- Build log heartbeat at 10:42:12 reports 1021 compiled, 647 reused, zero local units, one fleet unit, zero of one components staged and zero staging. The same counts persist from at least 30.1 to 35.6 minutes of native-build elapsed time. Local CPU and rustc RSS do not identify remote compiler progress.
- Fleet offload status at 10:42:03 identifies build PID 34446 as holding the single fleet unit, but does not identify its package, worker, remote operation, start time, or last progress. The requests directory was empty. Worker status was incomplete because its reader timed out; g1-m05 alone was marked working but was in workspace setup, so it cannot be attributed to this unit.
- No direct evidence establishes healthy remote progress or a true stall, nor a concrete deadline for fallback. The aggregate counters include historical deadline and silent fallbacks, not the current unit. Recheck the unit-specific remote operation heartbeat, age, timeout, and worker before judging its deadline; do not infer a fallback time from aggregate counters or the changing local CPU. No build was started or cancelled in this audit.
- The compiler store reported 23.2 GiB free versus a 26.8 GiB soft threshold; reclaim found units held by active builds. Initial admission said no fleet worker could take the 7824 MB wasm final, so final component staging was planned locally.
- Repo MCP fleet and lease status calls failed because their launcher could not locate the full native command; direct installed repo fleet status supplied the observations above.
