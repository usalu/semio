# 📈️ Progress Report (2026-12-03 19:30)

Follows [📈️progress-2026-12-03-night.md](📈️progress-2026-12-03-night.md).

## Progress

| Step | State |
| --- | --- |
| Discovery, catalog, `context_resolve`, `capabilities_*`, `inference_list`; note create, open, first validate, snapshot, history and workspace resources; `conversation_reply` | ✅ |
| MCP server start | ✅ `initialize` 54 s → 0.4 s; it had failed the 30 s client timeout at session start |
| stdio component build | ✅ |
| Note actions, export, repeated validate (guest load-stall fix) | 🔧 Note build 20 is in its last graph-read round (832 of 843 owners). Builds 18 and 19 failed on new infrastructure defects, all fixed below. |
| `artifact_create s.stdio.txt` | ⏳ Catalog regeneration with `stdio-text` runs after note build 20 |
| GIS component and inference | ⏳ after the catalog |

## Fixed since the night report

| Problem | Fix | Write-up |
| --- | --- | --- |
| Scheduler lock spun for a fixed 30 s, then failed a multi-hour build | A first-come, first-served queue that can be cancelled, a holder record, reclaim from dead holders, a shorter critical section (TS; Rust not yet compiled) | [🔎️scheduler-lock-timeout.md](🔎️scheduler-lock-timeout.md) |
| The graph slice grant shrank below the worker's measured need; cuts never converged and ended in exit 75 | A re-admission books at least the measured peak × 1.15 (minimum and floor); a worker over its grant is paused, not killed; run-alone replaces the final refusal | [🔎️plan-ceiling-too-low.md](🔎️plan-ceiling-too-low.md) |
| The MCP server took 54 s to answer `initialize`: dependency verification on every start | A sealed dependency stamp; the full verify runs only when the stamp does not match | [🔎️mcp-startup-dependency-verify.md](🔎️mcp-startup-dependency-verify.md) |
| `initialize` waited for a host capacity grant (27 s) | Resident servers start first and take their grant in the background | [🔎️mcp-startup-dependency-verify.md](🔎️mcp-startup-dependency-verify.md) |
| The graph cache image was full (980 MiB free of 3 GiB) while the host had 87 GiB free, so publication was refused | One shared planner (admit, grow or refuse), and the graph writer grows the image and retries | [🔎️graph-cache-headroom.md](🔎️graph-cache-headroom.md) |
| `repo test-file` reported results against a stale snapshot (only the test file itself was checked against the live tree) | The test's whole import closure and member directory are reconciled against the live tree | [🔎️stale-test-snapshot.md](🔎️stale-test-snapshot.md) |
| Graph reads restarted a full pass when changed paths affected no owner | An idle change seals the pass it already has; 500 unreferenced edits cost 1 scan | [🔎️graph-read-live-churn.md](🔎️graph-read-live-churn.md) |
| `tools setup all` held the dependency image for 50 min and installed nothing | A sealed store stamp skips the work, progress is counted, and lease waiters see the holder's phase | [🔎️tools-setup-lease-hold.md](🔎️tools-setup-lease-hold.md) |
| Host-capacity tests: stale oracle, and the pinned `uv` was not installed | The oracle now models the retain cap; toolchains are installed | [🔎️host-capacity-test-triage.md](🔎️host-capacity-test-triage.md) |

## Expected finish

1. Note build 20, then the note probe ([🧪️flow-note-actions.jsonl](🧪️flow-note-actions.jsonl)), which names the starved axis, then a fix and possibly build 21: 2–4 h.
2. Catalog with `stdio-text`, then the stdio probe: 1–2 h.
3. GIS build: 1–2 h.
4. Full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) and wrap-up: 1 h.

Realistic estimate: **2026-12-04 morning**. Each graph read still costs 30–90 min on this host.

## Anticipated

- The Rust scheduler tests run after note build 20 and have not compiled yet.
- Churn that does forget owners still costs one full pass per round, up to a bound of 4.
- Splitting `tools setup` into a shared phase and an exclusive commit needs its own ticket.
- The `🪶️slice-memory` size test and the `🎛️phase` and `⌛️wait` tests fail. They look unrelated, but none was checked against a run without the changes.

## Resource use

- **Agents.** Opus coordinates. Since the night report, 10 Sonnet agents have worked, one root cause each, with up to 3 at a time whenever their files did not overlap.
- **Memory.** 16 GB. The graph read peaks at 5–7 GB, so one read runs at a time.
- **Disk.** 87 GiB free.
- **Processes.** A redundant `tools setup all` worker that blocked note build 20 for 50 min was stopped.

## Long-term proposals

These are in addition to the earlier reports.

1. **Measured, not sampled, grants.** Every re-admission books what the work measurably needs. Broker relaxation only applies to unmeasured work.
2. **Resident servers never block their protocol on preparation or capacity.** The handshake comes first, and capabilities follow through `list_changed`.
3. **Every expensive verify is sealed by a stamp.** That covers dependencies, tool stores and snapshots. A full walk runs only on mismatch.
4. **Exclusive leases only for commits.** Long preparation runs shared, so readers are never blocked for minutes.
5. **Snapshots and tests reconcile their whole input closure.** A result for stale sources is a correctness bug, not a performance trade-off.
6. **Sub-agents never close the coordinator's ticket.** A sub-agent closed this one, and the coordinator reopened it.
