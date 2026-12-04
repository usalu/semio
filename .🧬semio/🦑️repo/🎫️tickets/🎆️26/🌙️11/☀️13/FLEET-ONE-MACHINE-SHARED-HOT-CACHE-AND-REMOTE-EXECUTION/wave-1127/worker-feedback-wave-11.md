# 📬 Worker Feedback Wave 11 (12/03 14:10)

Ten worker reports, forwarded by the user on 12/03: CAD critical path, focused native tests, edit restarts, XLSX throughput, PDF shards, native tests and Wasmtime, Norm, release stages, Process/Robotic, GIS, and Sourcing release.

## State at intake
- The landing train had been jammed since 12/03 05:00. 13 of 14 lands after 04:00 were refused, and only L10 and H388f2b landed. Causes:
  1. **Live-red deadlock.** The caching suite law refuses every land: the cargo-units launch test is unrouted and the budget-class oracle is red. The build-library suite law refuses every land: the queries test is unrouted. L7 fixes the caching half but is refused by the build half. H413e fixes the build half but is refused by the caching half.
  2. **Excused live reds still fail the gate.** H467c: both reds were reported as "red on the live tree too", yet suite-law reported FAILED and so did tests (0 s).
  3. **Cache-host CAS 507.** The store held 21.57 GiB against a 16.5 GiB cap, a cap that shrank under disk pressure. The server pin `remote-cache-live-<pid>` holds 79,649 objects (27 GiB) that cannot be collected, so writes were refused instead of evicted. As a result no fleet worker verified typecheck or suite-law.
  4. Rust gate H388f3: "group 1 done on local in 2470 s, 0 failing crates", but rust FAILED.
- An orphaned `bun test` of the sidecar ready probes (ppid 1) had been spinning for 46 h at 74 % CPU. Killed at 14:06.

## Themes (new or sharpened by wave 11)

| Rank | Theme | Reports | Existing | Lane |
|---|---|---|---|---|
| 0 | Landing train unjammed: live-red deadlock, excused reds still fail, CAS pin, Rust gate verdict | coordinator | L7, H413e | **U1 U2 U3 U5 LND** |
| 1 | **Edits never restart in-flight work**: graph reads and builds pin the implementation they started with (about 40 % of wall time) | 1, 2, 6 | H457 manifest, H419 drift recheck | **N1** |
| 2 | **Every grant, slot and lease has a liveness owner pid**, reclaimed within seconds of its death and shrunk to observed use when idle. Every lock wait is a queue with progress, not a 30 s timeout | 1, 3, 9 | H459 reservations (unwired), H461 | **N2** |
| 3 | **Pre-save peer edit validation** (`repo check <file>`: import resolution, registry ownership, specifiers) | 3, 6 | dangling-imports.py | **N3** |
| 4 | **Native test runner**: a filter that matches zero cases fails; suites are aggregated without stopping at the first one; a test execution receipt (binary digest, cwd, env, stack) lets one linked binary serve many filtered laws; per-test results | 2, 4, 5, 7, 8 | H468 closure | **N4** |
| 5 | **Pre-submission deadline and a shared per-endpoint breaker**: a compiler wrapper held cache connections for minutes while the scheduler showed zero work; fail over immediately when the content route is down | 2, 7 | H456 backoff | **N5** |
| 6 | **Remote fallback by cause**: 10,645 fallbacks against 17,280 offloads in 24 h, infrastructure and unmapped paths dominant. Classify declines before enqueueing, stable logical paths | 4, 6 | H406 | **N6** |
| 7 | **Bounded selected-generation graph read**: a CAD request timed out after 360 s waiting on graph reservation growth from 1.5 to 7 GiB; `selectedBuildPrerequisitesV1` off shared host custody | 1, 3 | H458, L10, L12 | **N7** |
| 8 | Crate-tree authoring: test-only fragments are emitted as normal deps (the EPW test lib ends up in release); the unused Flow codec dev edge | 1, 10 | — | **N9** |
| 9 | Release and activation phase receipts wired in (Hub, components, engines) | 6, 10 | H460, H479b, L11c (queued) | after the train |
| 10 | Feature-leaf split of the value, job and kernel facades (extern churn in 83/64/63 miss lines) | 4, 8, 9 | — | A33 measures first |
| 11 | Vite all-input startup receipt (CAD renderer and font prerequisites) | 1 | — | next |
| 12 | Independent product gates per feature (XLSX), PDF shard publication, acceptance resume per case | 4, 5, 8 | — | product backlog |

Reports: 1 CAD audit, 2 long-term focused tests, 3 edit-restart proposals, 4 XLSX throughput, 5 PDF shards, 6 native tests and Wasmtime, 7 Norm, 8 release stages, 9 Process/Robotic, 10 GIS, 11 Sourcing release.
