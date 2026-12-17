# Warden test files green (awdn35)

All paths under `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/`. Every file ran with `repo test-file <file> --language=en` and passed.

| File | Cause | Fix | Result |
|---|---|---|---|
| 🪓️memory-safety test | mixed fleet merge: `🪓️memory-safety/🟦️.ts` had lost the awdn23 ample rule (policy, `memoryAmpleV1`, Python oracle and fixtures were present) | `decideHostMemorySafetyV1` takes `observed`, derives `host` with pressure normal and `sustained=false` while `memoryAmpleV1` | pass |
| 🪜️victim-order | stale test vs the 2026-12-15 law (in-grant jobs that cannot pause are ended only when dire) | the within-grant ladder is asserted on a dire host (600 MB available) plus a non-dire host that ends nothing | pass |
| 🦺️victims-and-backpressure | stale test: `fixture.granted.at(-1)` after nested-grant cases were appended | select the case by name | pass |
| 🪺️nested-grants | stale test: a nested grant is its own reservation plus the unused part of the grant above (fixtures already say so) | expectations 2606, 2684, 800+1000-240 | pass |
| 🧱️containment | Python oracle `granted` lacked nested headroom and trees that leave out granted descendants | oracle ported (own-grant kinds, tree without granted children, unused headroom); 7 fixture cases agree with TS | pass |
| 📈️growth | stale test: the independent sibling also gets the funded parent's unused headroom | expected value derived by arithmetic; over-grant check made on a host below guard | pass |
| 🏎️match | stale test: `unadmittedWardenRootsV1` requires the light doors argument | pass `TEST_WARDEN_DOORS_V1` | pass |
| ⏱️overhead | test used `/usr/bin/time` (absent here, not cross-platform) | child writes `process.cpuUsage()` to `cpu.json`, parent reads it | pass |
| 🟦️.ts (top level) | feature gap: test expected the loop footprint port to answer from the tick table (`read` option, no extra /proc reads) | `defaultHostWardenPortsV1` keeps the latest charged table and answers `footprint` from it (`read` option added) | pass |
| 🌱️claim-growth, 🚪️door-capture | INCOMPLETE only for capacity; no change needed | retried | pass |
