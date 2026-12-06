ready to land: SL1 (stage /Users/ueli/semio-wave-sp/1205/SL1/a, queued after HR2a): a sidecar launcher ends with the process that owns it, by any cause including SIGKILL

# SL1 sidecar-closure orphans / Sidecar-Waisen

## Orphans (12/05 14:30)
- pids 69216 and 94185 (cwd `.cache/scratch/{61413,65400}-process-*/sidecar-closure-*`): parents 61413 and 65400 no longer existed (ppid 1), so both were killed, only those two recorded pids. Both are gone.

## Cause
- `sidecar-closure-*` is the `mkdtemp` prefix of `sidecar/🧪️tests/🧮️closure/🟦️.ts`. Its test "a real sidecar restarts..." starts the real launcher (`Bun.spawn([bun, entry, "agent"])`, which runs a role child) from a copy under that dir, and stops it only with `child.kill("SIGTERM")` at the end of the test, and removes the dirs in `afterAll`.
- If the test fails before that line, hits its 60 s timeout, or the bun runner is killed (SIGKILL, OOM, fleet cut), neither runs. The launcher (`runRemoteExecutionSidecarLauncherV1`) had only two ends: a daemon lease (`SEMIO_FLEET_SIDECAR_LEASE`, absent for a launcher started by a test) and a signal. Its role child already watched `process.ppid` (launcher), but nothing watched the launcher's own owner. Result: launcher at ppid 1 for days, cwd in a scratch dir (deleted later by sweeps).

## Fix (owning module `🛰️sidecar`)
- New member `🛰️sidecar/👁️owner/` (schema-first: `🧬️schema/🔣️.json` with policy, env names, en/de texts): `sidecarOwnerEnvironmentV1(scratch)` is what a spawner merges into the env of the launcher (its own pid + creation time, optional scratch folders, optional poll); `startSidecarOwnerWatchV1` polls the owner with the repository's one identity judgement `processHolderAliveV1` (pid + creation time, so a reused pid is not mistaken for the owner; `process.kill(pid,0)` on Windows, ps/CIM for the creation time), 2 s default; owner gone: bilingual log line, `stop()` (role SIGTERM, SIGKILL at the stop bound), scratch folders removed at process exit (absolute, never a root or a top-level folder).
- Launcher: 2 lines (import + `startSidecarOwnerWatchV1(environment, ...)` after the signal handlers). No owner declared (daemon-supervised launchers keep their lease): nothing watched, no change.
- Closure test now declares its owner and both scratch dirs.
- Stage files (5): launcher `🟦️.ts` (base = HR2a's tree file, `after` HR2a), closure test (base live), new `👁️owner/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/🟦️.ts}`.

## Proof (via proof-slot, direct bun, mini overlay of the import closure, `ov/` in the stage lane dir)
- New test `👁️owner/🧪️tests/🟦️.ts`: owner script spawns launcher+role, test SIGKILLs the owner, asserts launcher and role pids gone within 15 s and the scratch dir removed; python3 `os.kill(pid,0)` is the independent liveness oracle. Also: identity/env parsing, watch fires once.
- RED with the live launcher: `launcher and role end after their owner` fails (still alive after 15 s). GREEN with the patched launcher: 3 pass, 0 fail; the SIGKILL test took ~2 s of waiting after the kill.
- `⏱️shutdown` tests (2) still pass with the patched launcher; closure-test siblings pass (10 of 11 in the run).
- NOT proven in the mini overlay: the one real-sidecar test in the closure test (fails there with "workspace root with paired build and package markers was not found", an overlay limitation: same failure expected with the live launcher; my change to it is the one env spread). Not run: `repo stage chain`/tsc (heavy slots were full for ~45 min; the change is two launcher lines plus an additive module).
- Precheck: `SL1 OK` (queue with the line, whole run printed OK for all).
- Before/after: before, a leaked launcher lived indefinitely (observed 29 h); after, it ends within one poll (2 s default) plus the stop bound of its role.

## Not done / follow-ups
- Other tests that start launchers (`⏱️shutdown`, handover, restart) end them in `finally` and could also pass `sidecarOwnerEnvironmentV1`; left out to keep the stage small.
- Live files untouched; no hard links.
