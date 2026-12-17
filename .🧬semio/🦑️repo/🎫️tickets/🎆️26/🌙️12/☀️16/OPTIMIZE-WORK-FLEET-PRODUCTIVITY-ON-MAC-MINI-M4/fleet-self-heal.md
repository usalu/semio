# Fleet self-heal for macOS-paused and stalled workers

Builds on [the macOS application memory incident](../../☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/macos-application-memory-incident.md). Repo-side memory admission is that ticket's job; this one makes the fleet recover when an application was paused anyway.

## Findings

- A fleet healer already exists on every machine including g1-server (`🧷️sidecars/🚑️healer`, rendezvous-assigned peers, leases, audit in `<store>/v1/fleet/heal/audit/<healer>.jsonl`). It was extended, not duplicated.
- The old census listed stopped (`T`) processes of every user, and `resume` only accepted names in a fixed `agentNames` list (Codex, Claude Desktop, Terminal children were never resumed; `Codex` is not `codex`). The warden's own holds were not distinguished.
- The warden already sheds repo work early on 16 GB machines (guard 2.1 GB headroom, danger 1.25 GB, compressor 30 %/36 %, swap 35 %/55 % of RAM). Those thresholds fire before macOS reaches its critical pressure level; no change was needed, the missing piece was recovery after macOS pauses apps anyway.
- Unverified assumption: an app paused by macOS shows state `T` in `ps` and accepts SIGCONT. No paused app was present during this work, so the census reports `T` only. If macOS pauses by another mechanism the self-heal logs `exhausted` after eight attempts and the coordinator escalates.

## What changed

1. Census (`meshProcessCensusV1`): every stopped process of the gate's own user (uid filtered), with `comm`, `stoppedForMs`, `heldByWarden` (read from the warden suspension journals and pause receipts of a live warden). `status` also reports `orphans`.
2. `resume` (`meshResumeV1`): SIGCONT for any listed stopped process of the user; refuses pids of other users or not stopped, returns `held` for warden-held pids and never signals them. `agentNames` is removed.
3. Worker-local self-heal (`meshPausedHealV1`, started by the healer sidecar every `paused.intervalMilliseconds` = 10 s, no coordinator needed): after memory pressure (worse of warden `host.pressure` and `kern.memorystatus_vm_pressure_level`) has been normal or warn for 20 s, SIGCONT every non-held process stopped for at least 15 s; per-process back-off 20 s doubling to 5 min; after 8 attempts one `exhausted` event. Events go to `<mesh>/paused-heal.jsonl` and to the fleet audit as action `self-resume` (bilingual notices `paused.*`).
4. Coordinator (healer plan, pure): `resume-agents` now covers every non-held stopped process; new `end-orphans` (status `orphans` at least 1); new `escalate` when a peer is unproductive for 45 min (or never attested) and no allowed action is left out of cool-down: recorded as a failed audit row with the actions tried. Existing: restart-replica, adopt-code, collect-disk, reap-zombies, wake, direct-restart; bounded by per-peer cool-down, lease and 12 actions per hour.
5. Schema first: `🕸️mesh/🧬️schema` (`Policy.paused`, `Process.heldByWarden`, `GateStatus.orphans`, `PausedFixture`, `paused.*` messages), `🚑️healer/🧬️schema` (actions, policy, messages).

## Tests

- Language-agnostic: `🕸️mesh/🧪️tests/🧫️fixtures/🛟️paused.json` (13 cases) and 27 healer plan cases in `🚑️healer/🧪️tests/🧫️fixtures/🔣️.json`; independent Python oracles (`🐍️oracle/🐍️.py` in both) pass; Rust twins (`🦀️.rs`) extended with tests (not compiled here).
- Bun: `🕸️mesh/🧪️tests/🛟️paused.test.ts` (plan fixture, warden journal, census/resume against real stopped processes, self-heal ticks with back-off and events), updated e2e sshd test and healer round test.

## Not done

- Findings `worker-auto-healed` and `worker-heal-failed`: done, see the follow-up below.
- g1-m11 and g1-m16 refuse the mesh key (publickey), g1-m05 and g1-m18 are offline; those need operators.

## Deployment

The gate and the healer sidecar are replicated with the worktree; each worker's sidecar picks up the new code at its next restart or closure heal. The workers answered `orphans` in `status` already during the pass.

## Follow-up (2026-12-17): dry run, collect-disk root cause, heal findings

1. Dry run: `healRoundV1({dryRun:true})` plans only: no lease, no mesh action, no audit row (local or store), rows come back in memory with outcome `planned` (`AuditRow.outcome` enum extended, never persisted). The earlier `detail:{dry:true}` rows came from a stubbed `call` in a real round.
2. collect-disk root cause: `meshInstallLocalGateV1` wrote `mesh-schema.json` from the schema loaded in memory by the long-running sidecar but the gate source freshly from disk. A sidecar older than the tree therefore installed a new gate with an old schema copy (`policy.repositoryOwnedImages`, then `disk.buildOutputs` undefined on g1-m13, gate sha unchanged for 10 h). The schema copy is now read from the schema file next to the source, so the pair is always consistent. g1-m07 runs an older gate without the `retained-births` and `build-outputs` tiers (steps tiers 1-6 only) and its failures are real: build-images 24-50 GiB `image-held` by running processes and `worktree-source` census-only; it picks up the new tiers when its sidecar restarts on the new code. Reproduced with `repo fleet mesh call g1-m13 collect --json` (error as above) and g1-m07 (freed 8 MB only). The healer calls the gate `collect`, which runs all tiers of `meshDiskPlanV1` including `retained-births` and `build-outputs`.
   Failed audit rows now carry `detail.reason {en,de}` (bounded to 400) and, for collect-disk, `detail.collect` (freed, free before/after, floor, steps that freed bytes, four largest blockers); `healCollectSummaryV1`.
3. Findings (schema first): worker rows get `heals` (`readFleetHealsV1`: bounded tail read, `readers.healAuditTailBytes` 256 KiB of at most `maximumHealAuditFiles` 64 files, window `readers.healWindowSeconds` 3600, done/failed rows grouped per origin, action, outcome). `worker-auto-healed` (info, warn when one machine was healed `findings.healRepeatedMinimum` 3 times by the same action; one per action) and `worker-heal-failed` (alert per origin and action when the last failure has no later success; attempts and reason). Messages EN/DE, TS in `🚢️fleet-status/🟦️.ts`, Rust twin in `🧮️aggregate/🔎️findings/🦀️.rs` (+ `🧭️order` shape `heals`), Python oracle in `🧪️tests/🐍️.py` (generator + rules), runtime subset regenerated. Summary rows are unchanged (findings group by id), so the 16 KB budget is untouched.
4. Verification: healer bun tests 30 pass (new: dry run, failed reason); mesh bun tests 26 pass; fleet-status bun: new vector test (`🧫️fixtures/🩹️heals.json`, written by the Python oracle) and reader test pass, and TS findings equal the oracle on 600 seeded cases (222 with heal findings). Native `cargo check -p semio-framework-replica-sidecars -p semio-framework-repo-fleet-status --lib --tests` clean, `cargo test`: sidecars 21 pass, fleet-status 5 pass (incl. the heals vectors in both languages).
   Unrelated failures in fleet-status bun tests from others' half-done edits: seed101-78 `leasesOmitted` (2 vs 0) and the retired-state `worker-cache-refused-retired` cases; they fail identically with heal generation switched off.
