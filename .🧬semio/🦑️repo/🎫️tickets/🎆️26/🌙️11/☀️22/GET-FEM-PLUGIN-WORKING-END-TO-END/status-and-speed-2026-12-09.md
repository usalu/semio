# 📈️ FEM End-to-End Status, Problems, Resource Use and Speed Proposals (2026-12-09)

Follows `status-and-speed-2026-12-05.md`; its proposals 1–10 still stand, and this report adds only what the 12-07…12-08 pass taught. Evidence: `fem-end-to-end-evidence-2026-12-08.md`.

## Progress

**Done. The goal is met on the current build.**

| App | Pass | Fail | Notes |
|---|---|---|---|
| 2D editor | 180 | 0 | full matrix |
| 3D editor | 200 | 1 | the one failure is a timing flake; it passes on rerun |
| 2D viewer | 9 | 0 | |
| 3D viewer | 10 | 0 | |
| Probe-free rebuild, actions + playback | 35 / 35 per app | 0 | 0 console errors in every row |

- Nothing is in flight. All servers, build lanes and generated outputs are cleaned up.
- No finish date is open for the goal itself. The items under "Remaining" below are optional follow-ups.

## What went wrong and what was fixed (12-07 to 12-08)

| # | Problem | Fix | Cost |
|---|---|---|---|
| 1 | Command-panel commands and playback waited forever. Retained scope credits pinned the Source stock, so a new claim was never admitted. | `adopt_original_credit` now returns unspent items, bytes and work at once. The `receiving-admission` regression test failed before the fix and passes after. | about 6 h of diagnosis, mostly waiting for rebuilds |
| 2 | Machine bugcheck 0x0A at 03:22 with a -j6 build running and the replica applying a batch over NFS. | FEM_JOBS=4. The side session hardened the workers: preflight checks, crash dumps, no sleep, and the replica now forces each file to disk before recording it. | lost the night's build |
| 3 | Corrupt PDBs in the build lanes after the crash (LNK1285). | The pipeline wipes the lanes it finds corrupt. | 1 failed build |
| 4 | Replica schema deadlock. Peers wrote events with a new `kind` field. The local reader rejected them as corrupt, and the update that would teach it the new shape sat behind exactly those events. | Updated the journal module byte-exactly from fleet blobs and restarted the service. | about 3 h before the cause was clear |
| 5 | g1-m06 published about 61k deletes in 30 s from a wiped worktree. The delete breaker did not trip. | `restore-fleet-puts.py` restored about 29k files from hash-verified store blobs. 29 have no blob. | about 2 h |
| 6 | Restoring from git HEAD was wrong: `.git` is local and stale. | Reverted. The rule "never restore from HEAD" is in memory and in the report. | 20 min |
| 7 | A torn all-NUL `capture/🟦️.ts` broke the `repo` CLI. | The side session restored 29 torn files from state hashes. | — |
| 8 | Ungated `[stallprobe]` and `[PROBE4]` eprintln calls from the 12-07 investigation flooded the console (426 "errors" per row). | Removed with `remove-stall-probes.py`. | 1 rebuild |
| 9 | A peer's half-landed `semio_framework` re-export broke the rebuild. | Waited for one retry. | 12 min |
| 10 | `addBar` failed right after `addNode`. The harness could not find a Section row, because the virtualised tree had scrolled it out of the DOM. | `refId` falls back to a scrolling `findRow`. | 1 agent run |

Of about 26 h of wall time, roughly 60% went to work not caused by FEM: the crash, the replica damage and peer breakage. Roughly 25% went to serial wasm builds of 45–50 min each.

## Resource use: honestly, not saturated

- **CPU:**
  - The wasm builds ran at `-j 4` on a 16-thread machine. That was a deliberate trade-off after the -j6 build coincided with the bugcheck.
  - The browser matrix (about 2 h) and the builds ran serially, never together, for the same reason.
  - During matrix runs the CPU was mostly idle.
- **Agents:**
  - In this pass: 3 Sonnet agents (stall fix, playback analysis, addBar harness), 1 Haiku agent (debug-leftover audit) and 1 side session (crash hardening), which started its own follow-up session for replica durability.
  - Most of the time the critical path was a single serial chain: build, then publish, then verify. More agents could not shorten it, because every agent needs the same 50-minute build and the one machine's CPU.
- **Fleet:**
  - The shared work fleet was not usable for builds this pass. The repo build tool still stalls in source capture, so everything ran natively on one Windows worker.
  - The other 50+ machines did not contribute build or test capacity.

**Bottom line:** the limit was one machine, a 50-minute monolithic wasm link, and crash risk. The number of agents was not the limit. Proposals A–C below remove that limit.

## Anticipated risks

- Peer refactors can break the FEM build again at any time. Item 9 happened twice in one evening.
- The Windows worker can still bugcheck until the faulting driver is named. Running `windows-bugcheck-triage.ps1` elevated is the user's step.
- The replica's newer-shape rejection can recur on any machine that lags behind a schema change.
- Two unrelated unit failures, `quoted_original_close…` and action-bus `settled_construction…`, are still red.
- Optional hardening is open: a typed refusal when a receiving need exceeds the total Source stock.

## Clean long-term proposals (new since 12-05, ordered by payoff)

### A. Build once, on the fleet, from a sealed generation

Extends 12-05 #1 and #3.

- A build is a job on the fleet, keyed by the source digest of its crate closure.
- The first worker to build a digest publishes the rlibs and the final `.wasm` to the content-addressed store. Every other agent and machine fetches them instead of building.
- Builds run only on Linux workers. They have no Windows redirector, so they carry no bugcheck risk, and they use the full core count.
- Windows workers consume the artifacts.
- **Payoff:** a FEM-only change costs one build fleet-wide instead of one per agent. CPU capacity grows from 4 jobs to the fleet.

### B. Split the FEM component link

Extends 12-05 #4.

- Ship the framework core as a prebuilt wasm component and compose FEM against it, using the component model's composition.
- A FEM or framework-leaf change then relinks only its own component: minutes instead of 50.
- Keep the prototype profile non-LTO.

### C. Make the browser matrix a sharded fleet job

- The 400 rows are independent after boot. Shard them by area across N workers, each booting its own server from the shared artifact.
- With 10 shards the 2-hour matrix takes about 12 minutes.
- `run.mjs` already has `--only` by area and `--resume`. What is missing is a repo target, `repo test fem:matrix`, that fans the shards out and merges the `results.jsonl` files.

### D. Versioned journal events, with no deadlock on a newer shape

Fleet owners. The detail is in `replica-schema-deadlock-2026-12-08.md`.

- Each event carries a schema version.
- A reader skips an event of an unknown version, holds its origin's cursor, and reports "upgrade needed" without marking the segment corrupt.
- Code updates travel on a channel the old reader can always parse: a pinned bootstrap archive keyed by version.

### E. A delete breaker that actually trips, and a "wiped worktree" detector

- More than N deletes per second, or more than X% of the tree from one origin, must pause publishing and require a confirmation.
- An empty or missing worktree root must never be published as deletes. It is a local fault, not an intent.

### F. Promote the proven ticket scripts to repo targets

This ticket holds 188 shell scripts and 173 reports. Each new session rediscovers the native route.

- Move these behind the repo interface, as schema-first targets with progress and cancellation:
  - `fem-wasm-pipeline.sh`: build, guard, describe, materialise, serve.
  - `full-matrix-*.sh` and `matrix-v3/`.
  - `restore-fleet-puts.py`, `torn-state-hashes.ts` and `restore-torn-files.py`, as a `repo replica heal` command.
- Then delete the ticket copies.
- **Payoff:** a new agent runs one command instead of reading memory notes and 400 files.

### G. A forbidden-pattern gate for ungated diagnostics

- Raw `eprintln!` and `console.error` in `🧰️framework/**` outside the gated diagnostics facility fail the check.
- Probes go through `runtime_diagnostics_enabled()`, or a `debug_probe!` macro that compiles out unless a feature is on.
- This would have prevented item 8 and the console noise in every matrix row since 12-07.

### H. Test hooks instead of DOM scraping in the browser harness

- The harness reads entity ids by scrolling a virtualised tree, which caused item 10 and most timing flakes.
- Expose a read-only, test-only query on the app: entity ids by group, the selection, and the inspection target. The harness then asserts on state, not on pixels or the DOM.
- This removes a whole class of flakes and speeds every row.

### I. Crash-safe defaults on every Windows worker

Mostly done by the side session. Remaining:

- Name the faulting driver: an elevated triage run, which is the user's step.
- Cap parallel rustc jobs automatically from memory and the redirector load, rather than through an env var each agent must remember.
- A build lane that detects a mid-write crash (via a stamp file) and wipes itself.

## Summary for the next agent

1. Use the fleet artifact, and do not build locally if a digest exists (A).
2. Run the matrix sharded (C).
3. Never restore from git HEAD; heal from store blobs (F).
4. Keep probes gated (G).
