# Case-sensitive compiler lane for `dependencies`, and silent ready loops

## 1. 21d6df69 in the stage `dependencies` (g1-m02, g1-m16)

Throw site: `withRepositoryCargoPreparationV1` (`library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts`) calls `requireRepositoryCompilerCaseV1` (`compiler/🔠️case.ts`) first. On Darwin, without a funded lane (`repositoryFundedDarwinCompilerPresentV1`), it probes the original `rust` directory partition (`.cache/b/r`), finds it case-folding (APFS) and throws the `caseInsensitive` refusal (21d6df69). `repo dependencies sync --all` reaches it through `cargo` preparation (`NativeDependenciesScript.runWithControl`). The lane it needs is the funded compiler child under `darwinCompilerParent` (`repositoryFundedDarwinCompilerPlacementV1`, a case-sensitive APFS sparse image made by hdiutil without root).

Design fault: the only birth callers were `repo tools setup all` and MCP staging (`requireDarwinRustBirthAuthorityV1` accepted nothing else), and the ready loop runs `tools` after `dependencies`. The consumer could never get its lane. `birth-3db690…` on m02 is the retained birth of the 8 GiB `t` partition (see fleet-native-stage-faults.md), not a lane.

### Fix (consumer births its lane, no stage reordering)
- `🏗️build/🧰️tool-setup/🎯️role-scope/🧬️schema/🔣️.json`: new `CompilerLaneDemand` (`dependencies` + `sync|ensure`); `🟦️.ts`: `isCompilerLaneDemandV1`.
- `compiler/🍎️substrate/🌱️birth/🎟️authority.ts`: birth authority also admits the original `dependencies sync|ensure`; new `darwinRustBirthAuthorizedV1` (boolean). `🪪️claim.ts` (staged claim authority) the same.
- `compiler/🍎️substrate/🌱️birth/🛠️setup.ts`: new `ensureDarwinCompilerLaneV1(invocation, control)`: Darwin, authorized, lane absent -> `provisionDarwinCompilerSubstrateV1` (already skips when the original is case sensitive; refuses a case-folding lane).
- `preparation/🟦️.ts`: calls it right before `requireRepositoryCompilerCaseV1`. Without authority (other commands) the old refusal remains.
- Not done: reclaim of the leaked `birth-3db690…` on m02 (no gate verb deletes it; `collect` on m02 timed out after 7 min with no body; its retained-birth rule keeps anything written within the last hour). Retirement of the case-folding original `r` stays in `tools setup all` (`retireFoldSafeOriginalCompilerV1`).

### Tests
- New `role-scope/🧪️tests/lane-demand.test.ts` + `lane-demand.json`: pass; decisions replayed against SQLite (`json_extract`).
- Birth tests stubs extended (`🟦️.test.ts`, `claim.test.ts`, `🪙️funded.test.ts`); `claim.test.ts` passes. Other birth tests fail on in-flight edits of others (`TR is not defined` debug trace in `birth/🟦️.ts`, host floor, "Conflicting Native directory backing"), not on this change.
- `repo typecheck --local` on the 3 changed source files: 0 errors in them (11 errors elsewhere, other agents' work).
- Live check on g1-server: `repo dependencies sync --all` ran 5 min, then stopped with `Closed compiler builtin-read import coverage refused: birth/🟦️.ts has 1 built-in imports and the rewrite identified 2` (a `require("node:fs")` debug trace `TR(...)` added by another agent). So the lane birth on g1-server is NOT verified yet; rerun once that trace is removed. g1-server has a case-folding original `r` and (before this) no lane, so it will birth one (16 GiB parent + 11.5 GiB child, sparse) on the first run; 258 GiB free here.

## 2. Silent ready loops (g1-m17, g1-m01, g1-m06, g1-m14)

State read from the store (`sidecar-crashes.json`, `sidecars.json`, `attest.json`, `ready.json`):
- g1-m17: `ready.json` last written 2026-12-17 20:00 UTC (`native`, `Ambiguous Native storage backing 4c3523f8`). Roles `agent` and `health` crash-loop (17 crashes, 300 s wait): `Cannot find module …/🚧️blockers/🟦️.ts` and `Export named 'nativeImageBackingPhysicalBytesV1' not found`. Both exist in the source tree, so the replica of m17 holds an incomplete/older checkout. Its attestation: `sync:false`, `queue.incoming` 11741 -> 11783 in 2 min (inflow >= apply), 44 lost files. The boot daemon and the gate are fine. Gate `sync-on` answered `was: on`.
- g1-m06: same pattern: `agent`/`health` crash 68/13 times on `Cannot find module './🫧️hysteresis/🟦️.ts'` (file created 01:56 UTC); queue 105109 incoming, `sync:false`.
- g1-m14: `agent` crashes on `schema.definitions.SourceRootInputs.const` undefined (new code beside an old schema file: torn tree); queue 3596, `sync:false`.
- g1-m01: caught up now (`sync:true`, queue 0), agent restarted 03:08 UTC through its code-change handover; `ready.json` frozen at 04:46 CET Dec 17 with state waiting / `replica-catching-up` (13 events). The record was never refreshed after the replica caught up: no crash, no log line of the ready child in the 20-line tail. Cause not provable without a shell.
- g1-m16 (healthy): `sync:true`, queue 0, ready.json refreshed every 30 s.

Common cause: every silent loop sits on a replica that is behind (`sync:false`, queue of thousands) or just caught up, and the sidecar roles import their source from the live replicated worktree, which is torn while the replica applies events. The role crashes before it can write anything, so the record goes silent instead of saying "replica catching up". Healing restarts (boot-stage restart by healer, replica restart, rebaseline) cannot help since the cause is the apply backlog.

### Fix in source
- `sidecar/🚦️ready/🟦️.ts` `readyReplicaBacklogV1`: required `sync===true` to count a backlog, so a replica that is NOT in sync (the typical state after restart or rebaseline) gave `null` ("nothing to wait for") and the stages ran on a torn checkout and failed. A fresh attestation with a queue now counts regardless of `sync` (a plain attestation without queue stays `null`). The stall watchdog (`readyReplicaStallV1`) therefore also types a non-moving non-synced queue as `replica-stalled` instead of silence.
- Tests updated in `sidecar/🚦️ready/🧪️tests/🟦️.ts` (backlog with `sync:false`, plain record, stall). `bun test` of the file: the replica tests pass; one other test (retry exit 75 back-off) fails and is not related.
- Not done (design follow-up): a launcher that, on an import-class crash of the ready/agent role, publishes a typed `replica-catching-up` record into `ready.json` so `fleet why-not-ready` never says "record expired"; and apply-rate of the replica (inflow of ~850 KB Cargo.lock / 2.5 MB build-owners events from all origins exceeds apply on m06/m17).

## Observed state at write time (04:30 CET)
- g1-m16 ready; m02 `ready.json` fresh (04:22) but still `dependencies` fault until it runs the new sealed snapshot; m01, m06, m17 `ready.json` unchanged since Dec 17; m14 03:11.
- Remote fixes only reach machines when their replica applies the changed files; with queues of 3.6k to 105k events that can take hours.

## Files
See sections above (paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`).
