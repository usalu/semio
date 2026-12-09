# TS replica daemon: what deleting it means (analysis, 2026-12-09)

Order of the coordinator: delete the TS daemon modules and their wiring once the p95 target, the self-update proof and the entry suite are green, no fallback. This file records what the import graph says (script: scratchpad `g/refs.py`, regex over 29132 ts/mjs files) before any file is removed.

## What the TS daemon is

`🔁️replica/🟦️.ts` (3232 lines) is the whole TS replica engine (publish, follow, apply, state, git heal, repair, verify, snapshot, compact, join, seed) plus the daemon loop `runV1` (lines 2695 to 3232) and its helpers (2561 to 2690). Most of the file is shared by the CLI operations of `⌨️command/🟦️.ts` (`seed join run status snapshot relay compact compaction consolidate verify bootstrap-archive bootstrap-settle sync fleet rebase repair retire self-check conflicts undo confirm adopt relocate ...`). The Rust CLI has verbs only for `run`, `status`, `undo`, `confirm`, `self-check` and `time`.

## Live non-test consumers outside the replica folder (they break when the TS files go)

| consumer | uses |
| --- | --- |
| `🗺️topology/⌨️command/🟦️.ts` | type `StatusReportV1`; `runReplicaScriptV1(["status","--json",...])` of `🛟️supervisor` |
| `🗺️topology/🥾️provision/🟦️.ts` | type `ReplicaSinkV1` |
| `🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts` | `fleetCompactV1` of `🟦️.ts` (re-export of `🧮️operations`) |
| `🚢️fleet-status/📥️readers` | `🌊️backlog` |
| `🪪️graph-state/📥️replica` | `💾️state`, `📇️book` |
| `🗜️compaction` | `📣️conflicts` |
| `🧷️sidecars` readers (topology, remote-execution sidecar, resilience) | `🧷️sidecars` |
| build tooling (snapshot door, land flow, invocation) | `🚒️edit-health` and its `⏳️wait` |

30 files outside the folder mention `runV1`; the TS replica tests (`🧪️tests/🌪️harness.ts`, `🏁️race.ts`, `🌿️git.ts`, `🛟️boot.ts`, ...) drive two TS daemons end to end and are the TS side of the language-agnostic scenarios.

## Consequences

- Removing `runV1` alone removes the `run` operation, the TS supervisor child path (`🛟️supervisor` `--boot-child`), the entry boot fallback (`🥾️entry/🟨️.mjs` script daemon, boot version 12, its self-test scenarios) and every TS test that starts a daemon.
- Removing more removes CLI operations that have no Rust twin (seed, join, snapshot, compact, verify, conflicts, adopt, relocate, ...) and breaks topology provisioning, disk recovery compaction and the status reader of the topology command.
- Every deletion in the shared worktree replicates to all machines within a second; the TS machines of the fleet (g1-m01 ...) run the daemon from the worktree code and get no native binary until one is offered in the store (the native updater fetches the sealed snapshot of a machine that runs the digest, or builds).
