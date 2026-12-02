# Replica daemon wedged in `open` on g1-m07 (2026-11-30)

Worker g1-m07, worktree `/Users/ueli/Documents/semio`, store `/Volumes/semio-store` (NFS from 192.168.178.70).

## Symptom

- 09:53 the daemon (pid 60325) went silent after `store-unreachable ... stalled`, ignored SIGTERM, its journal segment stopped at 08:47 and was SIGKILLed.
- Every restart (8462, 12358, 13449, 15657, 16888, 18046) stayed in `beat.json` phase `open`, idle, silent. The boot stage only kills a daemon that is not ready after 15 min (`READY_MS`).
- Same picture as 2026-11-25 (down 08:59-15:46, "every start hung in `open()`").

## Where it hangs

- `sample <pid>` of the stuck daemon: main thread idle in `kevent64`, event loop healthy (`lagMs` about 100); one `Bun Pool` worker thread blocked in `__openat_nocancel` for the whole sample, thread state `S` (not `U`): this is not an NFS server stall, the kernel is waiting for an answer from the system (consent), not for the server.
- The open at that moment: `.cache/f/tmp` had just been recreated (`rm`, `mkdir`), then the next call is the first read of the store (`reclaimStagingV1`: `readdir(<store>/v1/tmp)`). With the fix in place the daemon names it itself:
  `{"event":"store-unreachable","path":"/Volumes/semio-store","stage":"open","reason":"open-stalled:staging"}`.
- Reproduced outside the replica (bun copy outside `~/Documents`, run as a launchd job, i.e. without the consent of an interactive session): `stat("/Volumes/semio-store/v1")` answers at once, every `readdir`/`readFile` below the volume never returns (8 s timeout x 3). Run from an interactive shell (inherits the grants of the Claude app) the same calls take 1 ms. A system python3 under launchd gets `EPERM` for the same listing.
- The consent is not given: `log show` (tccd) lists `AUTHREQ_PROMPTING kTCCServiceSystemPolicyNetworkVolumes` for `tech.semio.repo` (the launcher `~/.local/share/semio/launcher/bin/versions/5076492a40c1638d/repo`, installed 2026-11-29 16:36) at 06:45, 06:48, 07:35, 07:50, 08:20, 08:45 (the journal stopped at 08:47), 09:51 (two minutes before the daemon hung) and for `bun` (Documents folder) when a new launchd job starts. No `AUTHREQ_RESULT` ever follows: the dialogs are open on a screen nobody looks at. I did not and must not click them (approving a permission prompt is the owner's step; no sudo / admin prompt used).

## Cause

1. A new launcher / daemon identity needs the owner's consent (macOS "network volumes", "Documents folder") and until it is answered every `open()` of the volume blocks in the kernel, uncancellable.
2. `storeReachableV1` only did `stat(storeRoot)`, which the system answers without consent, so the store counted as reachable.
3. `openReplicaV1` had no deadline and no abort: its first store read (staging clean-up), the home record, the head and the own-tail replay blocked a worker thread of the shared fs pool each, the awaiting `open` never returned, `runV1` never reached its loop (no `store-unreachable`, no journaling, no attestation, no health), the abort of SIGTERM was never looked at (the promise chain was stuck), and the boot stage's only bound is the 15 min ready limit.
4. After `started` the daemon still issued unprobed store calls (attestation, sidecars), each one parking another pool thread; with about 9 of 10 pool threads parked every local file operation queues behind them (observed: 9 threads in `openat`, loop silent, `health.json` frozen).

## Fix

All in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`:

- `🔁️replica/🔌️store-access/🟦️.ts` (new): `probeStoreAccessV1(root,deadline)` runs a stat plus a listing in a dedicated worker thread with synchronous calls, so a blocked open parks only that thread, never the shared pool. Typed result `ok | missing | denied | waiting-for-consent | stalled` (stat answered but the listing did not = consent; nothing answered = hard mount). One probe per root, shared by all callers while it is blocked.
- `🔁️replica/🟦️.ts`:
  - `storeReachableV1` now needs the probe to say `ok` (it keeps the injectable `stat` in front, so the fault-injecting tests are unchanged); `storeAccessSeenV1(root)` exposes the last finding; `store-unreachable` carries it as `message`.
  - `openReplicaV1(options,sink,signal?)`: every store read of the open (`staging`, `home`, `head`, `tail-head`, `tail`) is bounded by `openStoreMillisecondsV1` (10 s) and by the abort. The first stall latches: it emits one typed `store-unreachable` (`stage: open`, `reason: open-stalled:<step>`), skips the remaining store steps and the open returns with the local state, so the daemon runs degraded: its loop probes the store, reports `store-unreachable` and recovers by itself.
  - The skipped steps (staging clean-up, home key check which can still raise `OriginTakenV1`, own-tail replay) are kept in a `WeakMap` and run by `catchUpReplicaV1` in the first store turn after the store answers again.
  - `runV1` opens through `openWatchedV1`: an abort ends the wait at once (the stale lock of the abandoned thread is taken over after exit), and an `error` event of stage `open` repeats every 30 s while the open is blocked on local state, so `status` and the log never show an idle-looking daemon.
- `🛡️resilience/🧱️attestation-support/🟦️.ts`, re-exported by `🛡️resilience/🟦️.ts`: `withinDeadlineV1(work,ms,signal)` (typed `StoreStalledV1`, abort reason, `Infinity` = no deadline).
- `🔁️replica/🛟️supervisor/🟦️.ts` (`scriptMainV1`): a stop signal always ends the process; when the run has not returned `graceMs - 5 s` after the abort the process exits with 143 itself, so a read stuck in the kernel can no longer make SIGTERM look ignored.

Not done (and why): a local journal that keeps writing events while the store is unreachable. The journal of this system is the store (`origins/<origin>/segments`); an outbox that spools events locally and ships them later is a new subsystem (event format, ordering with remote winners, compaction). What the daemon does today while the store is unreachable: it stays alive, keeps its durable hints (`.cache/f/hints`) and its stat table, and when the store answers again it sets `full=true; nextWalk=0` so every edit made meanwhile is published by the full scan; nothing in the worktree is lost, only visibility to the other machines is delayed. The consent itself has to be answered by the owner on this Mac (System Settings, Privacy and Security, Files and Folders / Network Volumes for `repo` and `bun`), another agent is building the launcher consent probe (`ensureLauncherConsentV1`).

## Tests

- `🔁️replica/🧪️tests/🧊️open-stall.ts` + `🧫️fixtures/🧊️open-stall.json` (8): deadline helper (value, never returns, aborted, no deadline), open returns within the deadline and reports `open-stalled:<step>` for `staging`, `home`, `head` (reads that never return, injected through the `node:fs/promises` mock), the catch-up completes once the reads work again, an abort ends a daemon whose open is blocked on the local state and the 30 s `error` event of stage `open` is sent.
- `🔁️replica/🔌️store-access/🧪️tests/🟦️.ts` + `🧪️tests/🧫️fixtures/🔌️store-access.json`: a listed directory is `ok`, a missing mount `missing`, a worker that stats and never lists `waiting-for-consent`, one that never answers `stalled`, a blocked probe is shared.
- Results (`repo test-file`): `🧊️open-stall.ts` 8/8, `🛡️resilience.ts` 25/25, `🛟️boot.ts` 24/24, `🧪️tests/🟦️.ts` 70/70. `🔌️store-access/🧪️tests/🟦️.ts` 5/5 with `bun test ./🔌️store-access/🧪️tests/🟦️.ts` (`repo test-file` reads a source snapshot that does not contain the new fixture `🔌️store-access.json` while this replica cannot publish, so it reports a missing module; rerun it once the replica is healthy).
- `🏁️race.ts` has one failing test, "an ordinary large outbound preparation ... or publish replaced bytes" (51/52). It fails identically with every change of this ticket switched off through a load-time source rewrite (probe, open wrapper, catch-up, attestation gate), so it is not caused by them; the staged-put / outbound code of that test is in flight by others.

## Lost or overwritten work (`.cache/f/lost`)

662 files are kept in `.cache/f/lost`. Since the journal stopped at 08:47 the only `overwritten` records are for `offload-reachable.json` (08:20, g1-server, before the wedge) and five source files that the short healthy run at 11:36 displaced by newer events of g1-m02 / g1-m08. Their previous local copies are not in the store (the local edits never got published during the wedge) and are kept untouched:

- `lost/1796032772475-000000-g1-m02/.../♻️reset/🟦️.ts`
- `lost/1796034475421-000001-g1-m08/.../♻️reset/🧪️tests/🟦️.ts`
- `lost/1796034034675-000000-g1-m02/.../📸️snapshot/⏩️advance/🟦️.ts`
- `lost/1796034036993-000000-g1-m02/.../📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`
- `lost/1796033524087-000001-g1-m08/.../📸️snapshot/🔣️.json`

The winners are newer refactors of the same functions (for example `workspaceOfFrozenOriginV1` became `frozenOriginOfV1`), the lost copies are the older state; `git merge-file` against `HEAD` gives conflicts in four of them, so the owners of those areas (budget reset, snapshot advance) decide whether anything of the local copies is still wanted. Nothing was merged or removed by me.

## State after the fix (12:02)

- The daemon (boot child, worktree code) reaches `phase: run` within 5 s of its start, writes `health.json` (`store: stalled`) and says `store-unreachable ... message: waiting-for-consent`; `status` prints "The store has not answered since 45 s (stalled); local work continues and the daemon resumes by itself when the store answers again". SIGTERM is honoured (verified: the traced instance stopped gracefully on the signal of `timeout`).
- It is not yet journaling: segment 17 of g1-m07 (head `1796035004660`, written by my traced shell-launched run at 11:36, which has the consent of the Claude app) is the newest; the daemon of the service cannot open anything on `/Volumes/semio-store` until the owner answers the open consent dialogs on this Mac. After that it catches up without a restart (`catchUpReplicaV1`, full scan on `store-reachable`).
- Left running: the boot stage (pid 60053, resumed after a `SIGSTOP` of a minute during diagnosis) and its daemon child. No launchd job, no `~/.bunfig.toml`, no `sudo` and no admin prompt of mine remain.
