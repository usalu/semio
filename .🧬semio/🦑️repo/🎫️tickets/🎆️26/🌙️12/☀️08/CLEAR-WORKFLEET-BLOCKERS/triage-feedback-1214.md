# 🧭 Triage of the worker feedback wave (14 Dec 19:05)

## Did our work reach the workers? No.

`repo fleet status` at 19:05:

| State | Workers |
|---|---|
| ready | 0 |
| working | m11 (repo-mcp, 29 failures in 872 attempts), m12, m14 and m20 (all three still compiling in setup stage `native`) |
| silent | m01, m02, m03, m04, m06, m07, m08, m10, m13, m15, m16, m17, m18 |
| offline | m05, m19 |
| absent | m09 |

- **Flights:** 83 landed 14:29. 84 has been flying since 18:55. Both installed on g1-server only. A worker gets new code only by passing its own `native` and `repo-mcp` setup stages, and none has.
- **Offload:** fleet offload is 0. The fleet ran nothing remotely.
- **Remote cache:** `cache.refused.unreachable` is 12k per 15 minutes, on every origin. The fleet shares no compiled units, so every machine compiles everything. Many reports from the wave confirm this ("stage cache 0 fleet hits", "401", "16 GB hosts compile instead of fetch").
- **Stale stage faults of silent workers:**

| Worker | Stage fault |
|---|---|
| m02 | `workspace` fails: a captured workspace path is required for `vitest/config` (snapshot capture of `node_modules`) |
| m06 | `native` fails: the launcher file `🚪️shims/🟨️.mjs` is missing |
| m07 | an unowned Cargo compiler configuration flag |
| m08 | its replica has stalled with 693k events queued |
| m10 | `EACCES` lstat on `◻️2d/.../Cargo.toml` (the "0666 directory flips" from the wave) |
| m19 | a repo-cli compile error |

- **Disks:** m16 has 0.5 GB free, m17 2.4 GB, m18 4.4 GB (with 32 GB of swap) and m11 23 GB. DSK's reclaim is not on any worker yet.
- **Broken crates:** 4, namely dashboard-terminal-laws, os-store-document, plugin-commit-witness and renderer-wgpu-media-transfer.

## Ranked blockers

| # | Blocker | Lane |
|---|---|---|
| 1 | No worker reaches ready: setup compiles locally, an install fails on live-tree churn (exit 75), and per-worker stage faults remain | NTB (done, awaiting flight 84), SEAL, **WRV** (revival: stage faults, remote restart and collect) |
| 2 | The remote cache is unreachable and offload never reaches the fleet, so nothing is shared | **RCU** |
| 3 | The replica applies multi-file changes file by file and older copies overwrite newer ones, leaving half-landed refactors (the most-cited item in the wave) | **ATM** (atomic change sets plus a base-hash guard) |
| 4 | Graph planning costs 30–70 min per restart and 2–7 GB per slice | GRF2 (in progress), later a persistent and fleet-sealed plan |
| 5 | Broken crates and a late compile failure (errors found 30 min into a launch) | **CRT** (fix the 4 crates now), later a pre-launch `cargo check` gate |
| 6 | Non-hermetic law tests (thread-local leaks cascade) and opaque test-file output ("1 fail") | **HRM** |
| 7 | Disk reclaim that waits on a reclaim that never starts, and collectors that delete in-use images | covered by WRV now, DSK's policy, and later one shared in-use registry |
| 8 | Memory admission has no priority or preemption and doesn't name foreign memory (fseventsd, fsmonitor) | follow-up lane |

## Long-term proposals, queued after the blockers above

- **Builds:**
  - wasm guest contract derived from the exported WIT/ABI surface, not from a file list;
  - content-addressed wasm stage cache;
  - split giant crates (draw, hub pdf, stdio-semio, document_records);
  - incremental wasm guests with per-agent target directories;
  - one shared build directory per workspace;
  - fast/full test tiers;
  - budgets measured as data.
- **Dev loop:**
  - hot-swap of guests and the dev server;
  - one `repo e2e` command;
  - `--source=<snapshot>` for builds;
  - a journey preflight;
  - acceptance self-diagnosis;
  - resumable acceptance phases.
- **Observability:**
  - `__semioStallReport`, with a gate ring buffer;
  - a persistent MCP server log;
  - `repo status --agent`;
  - `repo wait <run-id>`;
  - `--retry-transient`;
  - one failure summary per run.
- **Graph:**
  - a persistent memo across restarts;
  - plan per target closure;
  - one plan sealed per fleet;
  - single-target index lookups.
- **Hygiene:**
  - test discovery by convention, with a lint;
  - a lint against absolute paths in receipts;
  - a source-size alarm at 85%;
  - schema-generated projections, fixtures and census counts;
  - a single status file per ticket;
  - claims enforced by the daemon.
- **Host:**
  - snapshots kept out of FSEvents churn (APFS clone on a volume without an fsevents log);
  - fsmonitor memory;
  - host profiles;
  - remote reboot watchdog.
