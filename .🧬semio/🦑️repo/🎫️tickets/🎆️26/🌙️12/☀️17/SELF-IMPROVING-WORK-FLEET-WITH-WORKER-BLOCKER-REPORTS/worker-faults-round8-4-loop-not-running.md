# Fault 4, round 8: "the readiness record has expired" (2026-12-19 20:55 CET)

Evidence: store `ready.json` / `attest.json` / `activity.json` ages and mesh `status` per worker. The reader keeps the `max(mtime)` of `pool.json`, `attest.json`, `head.json` as heartbeat.

| Worker | ready.json age | Machine/replica | Finding |
|---|---|---|---|
| g1-m01 | 64 h (stage native back-off, `Signal SIGTERM to -68792 refused`) | replica alive (pid 2205, boot `running`), attest and activity fresh | Readiness loop not running: nobody rewrites the record, the machine itself is alive. |
| g1-m03 | now fresh | replica `starting` | Recovered since the sighting (record ready, refreshing repo-mcp). Nothing to do. |
| g1-m04 (linux) | 6.5 h (worker-status, capacity fault) | replica alive (pid 3941211), attest fresh, no activity.json | Readiness loop not running while replica is alive. |
| g1-m05 (windows) | 39 h (native, running) | replica `null`, boot `exhausted`, attest 172 min | Replica gone and exhausted its restarts; machine itself reports uptime. Loop and replica both dead. Operator or `restart-replica` needed. |
| g1-m08 | 4.6 h | mesh `status` returns nothing (unreachable) | Machine silent (off, asleep or mesh gate down). |
| g1-m12 | 5 h | mesh unreachable | Machine silent. |
| g1-m18 | 14 h | replica `starting`, uptime 47 h, attest 14 h old | Replica stuck in `starting`; loop not running and no heartbeat for 14 h. |

Before: all seven read "the readiness record has expired", whatever the cause. A running machine whose loop died and a powered-off machine looked the same.

## Fix
`🩺️why-not-ready` (schema first): the one bare detail `detail-record-stale` is replaced by two typed ones, chosen from evidence the reader already holds.
- `detail-record-loop-stopped`: record older than the offline window while the machine heartbeat is younger than it. English and German text with `{age}` and `{beat}` minutes.
- `detail-record-machine-silent`: record and heartbeat both older (or no heartbeat). Text with `{silent}` (minutes since the last sign of life) and `{age}`.
The kind stays `unverified-record`; the old key is removed (no compatibility). TypeScript (`🟦️.ts`), Python oracle (`🐍️.py`), Rust twin (`🦀️.rs`) and the shared table `🧪️cases.json` (2 new cases, 13 kinds in the table, 23 cases) agree; the store-reader test asserts the typed text on a real directory.

## Tests
`bun test --timeout 200000 ./…/🩺️why-not-ready/🧪️tests/🟦️.ts`: 10 pass (Python oracle agrees on all cases in both languages).
Not run: the Rust twin (`🧪️tests/🦀️.rs` reads the same cases file) was edited but not compiled here; its crate was not located within this task.

## Not fixed
Why the loop of m01 and m04 stays down (no restart by the healer) is not established from the store; the fleet now says so explicitly. m05 replica `exhausted`, m18 stuck `starting`, m08 and m12 unreachable are operator or mesh matters.
