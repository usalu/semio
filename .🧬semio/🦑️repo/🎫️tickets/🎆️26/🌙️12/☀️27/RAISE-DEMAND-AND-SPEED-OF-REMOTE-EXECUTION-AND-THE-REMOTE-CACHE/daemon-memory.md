# 🧠️ What fills the replica daemon's process tree, 27 December 2026

Read-only. Measured on the hub at 09:30 with `footprint` (memory the kernel charges to a process). Workers publish only the sum of the tree (2.9 to 6.8 GB); their split is inferred from the hub.

| Hub, 33 processes, 5628 MB | MB |
|---|---|
| native daemon `repo replica run` | 1990 to 2284 |
| cache server and its child (hub only) | 1036 |
| compile-health: its Cargo run with compilers | about 850 |
| build agent | 282 |
| compile-health sidecar | 241 |
| ready | 165 |
| scheduler (hub only) | 143 |
| healer, power, hosts, boot | 63, 44, 38, 35 |
| four launchers (agent, cache, health, scheduler) | 33, 31, 30, 29 |

A quiet worker has: daemon 2.0 to 2.3 GB, agent, compile-health, ready and the small ones about 0.9 GB, together about 3 GB (g1-m14, idle: 3.3 GB). More than that is work: compile-health's Cargo, graph readers, jobs.

**Correction, 09:40:** the workers do publish the daemon itself (`memory.json`, `tree`). It holds 2.3 to 3.9 GB there, median 3.1 GB on 14 workers, more than on the hub (2.0 to 2.3 GB). The remaining sidecars of a worker then take about 0.5 to 1 GB. Why workers hold more is open.

## The daemon

- No leak: g1-m10 held 4.7 GB in its tree 12 minutes after a restart, g1-m02 4.7 GB after 71 hours.
- All of it is heap: 1442 MB small and 532 MB large allocations, no mapped files; 367 MB of the small part is reclaimable.
- Its table of known files (`Replica.files`) has 1,382,365 rows: 416,629 live files and **965,736 deletions** (70 %). Counted in `state.ckp`. Age of the deletions: 16,989 under 2 days, 85,150 up to a week, 777,486 up to 30 days, 86,111 older.
- The same data takes 205 bytes per row in the checkpoint, 284 MB in all, as columns. In memory every row owns its path, clock and hash as separate strings.
- Paths are held again in `Replica.manifest` (HashMap) and `ManifestDigest.terms` (live files only).

Estimate from the type sizes, not measured: `files` about 440 MB (260 of it deletions), `manifest` up to 400 MB (240 deletions, if it holds the same rows; not checked), `terms` about 160 MB.

## Levers

1. Hold deletions compactly (path hash or shared path, clock) instead of as full rows: 200 to 450 MB per machine. No semantics change: the deletions stay known.
2. Share one path string between the tables: about 130 MB.
3. Columns as in the checkpoint for everything: at most about 1 GB, but a rebuild of the engine's core.
4. Forgetting old deletions: not proposed. They stop a machine that was away from bringing deleted files back.

All of it is native code, so binary 2 or later.

## Can sidecars share one process?

Yes, technically, but it brings little. Launchers of agent and health, power, hosts, healer and boot take about 240 MB on a worker; one process for them would take perhaps 80 MB. Saving about 160 MB, for the price that one crash or one stalled loop hits all of them. The large ones (agent, compile-health, ready) need their memory for data, not for the runtime: an empty Bun launcher takes 30 MB.
