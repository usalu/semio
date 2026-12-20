# Workers ready but "no registration with the scheduler"

## Evidence
- `repo fleet why-not-ready` reads the scheduler roster (live worker registrations, `POST /v1/workers`), not the store. Registration is held by the `build-agent` role process of the worker; it is lost when that process ends (`worker stopped`).
- `g1-m13/14/15` roles in `sidecars.json`: no crash loop (build-agent restarts 0, no crash ladder, `sidecar-crashes.json` loops empty). The agents had only just started (startedMs about 11:33Z) and are registered now (why-not-ready: all three "registered").
- m13 `build-agent.log`: 11:31:40 `Fleet collection 515fd54dbf35 from g1-server: stale-daemon, implementation`; SIGTERM then SIGKILL to the replica daemon 15397 and every descendant (agent children, the worker pid 10247); 11:31:42 `worker stopped`; new daemon boot 11:31:56; `worker registered` only 11:33:17 (about 95 s gap). m15: stopped 11:31:45, registered 11:33:01. m14 (agent code handover, not collect): `registered` 11:38:36 before `worker stopped` 11:38:36, zero gap.
- No crash error lines: the roles did not crash; they were killed by `stale-daemon` collect.

## Root cause
The topology declares `build-agent`, `build-scheduler`, `build-cache` as `outlives: true` (schema text: the roster dropped to 5 to 9 workers for 1 to 2 minutes eight times on 2026-12-18 whenever the daemon restarted). The sidecar launchers are detached children of the daemon, so the daemon is meant to restart without touching them and the next daemon adopts them. The `stale-daemon` fleet-collect class ended the whole owned process tree of the daemon (`terminateOwnedProcessTreeGracefullyV1`: descendants by parent pid), which includes those launchers and their roles. Every collect wave on code change therefore deregistered the workers for daemon boot plus role start (60 to 95 s under load), the same few minutes in which why-not-ready showed "no registration".

## Fix
- `🔨️modules/🏃️process/🪓️termination/🟦️.ts`: `GracefulTerminationV1.spare` and `withoutSparedRowsV1` (pid + creation time, subtree spared); the graceful termination ends the tree around spared processes.
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts`: `outlivingLaunchersV1` names live launchers of `outlives` children from their records.
- `📚️library/🏗️build/🧺️fleet-collect/🔄️stale-daemon/🟦️.ts` (new port `spare`, passed in the terminate target) and `🔌️real/🟦️.ts` (reads topology + records).
- Self-heal of a lost registration inside a live agent already exists (heartbeat answer `known:false` triggers re-register; registration retry 250 ms to 5 s).

## Tests
- `termination/🧪️tests/🛟️spare` (fixture + Python oracle + real process tree: launcher survives, root and sibling end).
- `fleet-collect/🧪️tests/🔄️stale-daemon/🟦️.ts` asserts the spare list reaches terminate.
- `sidecars/🧪️tests/🟦️.ts` new test for `outlivingLaunchersV1`.
- 20 + 2 pass, 0 fail.
