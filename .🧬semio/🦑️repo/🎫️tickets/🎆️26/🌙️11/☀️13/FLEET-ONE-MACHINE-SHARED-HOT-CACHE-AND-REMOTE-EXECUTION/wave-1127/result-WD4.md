# WD4: WD3a restaged onto live (12/07)

Stage `/Users/ueli/semio-wave-sp/1207/WD1/a` (queue id WD3a, 2nd line, unchanged). Precheck was no-base on the warden schema and 4 memory-safety files; live had added the 12/07 law (one victim per tick unless growing, tiny-victim floor, `suspend` verdict, capCritical ranking, churn managed-share rule, infrastructure never a victim).

## Merge decisions
- `memory-safety/🟦️.ts`: live file plus WD3a's foreign/emergency/over-grant logic. Local `trigger` split into `reason` (what live computes) and `trigger` (foreign overrides it). `eligible` keeps live's infrastructure and tiny-victim terms plus `ours` and the spare set. Victim order: capCritical, lastResort, (foreign: over-grant before within-grant, largest overage), then live's suspended, least progress, weight. The managed-share `unmanaged` guard does not apply when foreign (it would block over-grant cancels); swap-churn pausing keys on `reason`. Apply step: spared subjects lose suspend/guard cancels, spared suspended ones resume, live's suspend verdict kept.
- Oracle `🐍️.py` mirrors the same; schema 3-way merged clean (two new Policy values, three new trigger texts en+de).
- Cases: live's 45 cases plus WD3a's 5; WD3a hosts get compressed growth 600 MB/min so several over-grant victims in one tick stay testable under live's one-victim rule. All 45 live expectations unchanged except the added `foreign`/`spare`/`resume` fields (verified).
- Tests: live's new invariant test kept, suspend filter combined with resume filter.
- Bases refreshed to live (stage.json hashes, base/ files).

## Proof
`repo capacity run --memory=3584 --lang=en -- repo stage test <stage>`: warden tests 82 pass 0 fail, memory-safety tests 12 pass 0 fail. Precheck: WD3a OK. The earlier protected/grant-shelter/replay suites were not part of the stage-test selection this time.
