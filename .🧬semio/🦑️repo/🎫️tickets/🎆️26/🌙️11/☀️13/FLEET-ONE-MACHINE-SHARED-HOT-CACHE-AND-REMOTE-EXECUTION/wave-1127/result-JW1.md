# JW1 12/07: journal-host singleton, watcher load on fseventsd, FSEvents users

## 1. Singleton bug (stage JW1a, /Users/ueli/semio-wave-sp/1207/JW1/a)
Cause (three faults in `🏡️resident/📜️journal/🟦️.ts`):
1. `takeChangeLockV1` replaced a lock whose owner is alive but whose heartbeat is older than 5 s (a process stalled by swap/fseventsd). The stalled owner (65285) never looked at the lock again.
2. Host poll and service timer never checked ownership, so the loser ran for 4 hours with its own watcher and journal.
3. `stop()` of host and service removed the lock directory, heartbeat and wrote `state.json` unconditionally. The SIGTERM of 65285 therefore deleted 71371's lock (`journal-host/lock` is gone now: only `heartbeat` and `requests` remain) and overwrote `440cffa5563d/journal/state.json` with the loser's epoch and `ready:false reason SIGTERM`.
Also: remove-then-mkdir by two takers could delete each other's fresh lock.

Fix: `changeLockOwnedV1` / `releaseChangeLockV1` (release only when pid+startMs match), host poll and service timer stop with reason `lock-lost` and touch nothing of the new owner, takeover under a `lock.takeover` directory mutex with the owner record re-read inside it, and the taker SIGTERMs a stale owner that is alive (identity verified by start time), so two live owners cannot coexist. No Rust twin holds this lock (grep owner.json in rs/go: none); the watcher exits when stdin closes.
Tests (`🧪️tests/🔒️lock/🟦️.ts`, 5 new): host lock-lost, service lock-lost with unchanged state.json, mutex refusal and stale-mutex reclaim, stale live owner is ended, release only by owner. Independent oracle: foreign owners are real `sleep` processes with start times from the process table. Red: 3 pass / 5 fail (before). Green: see coordination.md.

CURRENT LIVE STATE (not fixed by stage, needs a host restart): host 71371 has no lock and `state.json` says ready:false for epoch 5d1d1a2e66d450d8 (the dead loser). 71371 still holds a service entry for that directory and ignores new open requests (`services.has`), so consumers see no journal and walk the tree. A SIGTERM of 71371 after JW1a lands gives a clean new epoch (kill is the owner's call).

## 2. Watcher (`🔭️watch/🦀️rust/🦀️.rs`, running pid 71394 `serve`, one stream on the repo root)
- since: only from an explicit `--since` with matching device uuid and within REPLAY_HORIZON 1800 s, else now. The hub passes `--since` only on watcher restart. No unbounded replay.
- Flags: FileEvents + NoDefer + WatchRoot on the repo root only (`/Users/ueli/Documents/semio`). Kernel-side exclusion list (max 8, `.take(8)`): .git, .cache, .r, .🧬semio/🦑️repo/⚡️cache, tickets, bazel-out, bazel-bin, bazel-testlogs; the 9th (`bazel-semio`, a symlink) is dropped and `node_modules`/`target`/`__pycache__`/`.venv` are filtered only in the callback (FSEvents cannot exclude by name). The heavy trees (.cache, tickets) are excluded by the kernel.
- Latency 5 ms (policy). Restart path stops, invalidates and releases the old stream; one stream per root, one watcher process per host.
- Not watched: `~/.l`, `~/.l-H403`, overlays (outside the root).
- Measured: the watcher has no counter; its output is tiny: journal log 112fdfb43db22e6c is 39 KB after 3.5 h (the previous host's epoch wrote 1 MiB per 1-2 min only in heavy bursts). pid 71394 uses 4 MB RSS. Raw callback rate is not observable without instrumentation.
- Conclusion: no change staged. The 23 GB / 100 % CPU of fseventsd comes from the volume-wide event log (APFS clone storms in `~/.l/*`, 195k files each), which fseventsd keeps for every event whether or not a client watches. Watcher tuning cannot reduce it. Only an excluded volume (`.fseventsd/no_log`) or less cloning does. Possible small follow-ups (not done, need a Rust rebuild and a new binary hash): REPLAY_HORIZON 1800 -> 600 s, latency 5 -> 20 ms.

## 3. Other FSEvents users
- Replica relay pid 87656 (`🤝️shared-worktree/🔁️replica`): no `watch(`/FSEvents/recursive watch in its code; it scans by polling. Its 3 KQUEUE fds are bun's own.
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/👁️observation/🔌️system`: `fs.watch(..., {recursive:false})`, kqueue/per-directory, scoped.
- No other repo code registers FSEvents streams on overlay roots; the only process holding streams on the repo is semio-repo-watch 71394. Claude app helpers and editors outside the repo are not inspected.

## 4. fseventsd footprint with the one watcher (coordinator request, 12:52-13:04)
Fresh fseventsd 92133 (started ~12:51) with only watcher 92685 running, sampled every 30 s (`/Users/ueli/semio-wave-sp/1207/JW1/scratch/fsevents-growth.log`, sampler keeps running to ~13:15): mem 3.5 MB at 12:53, 4.1 MB at 13:04, compressed 16 KB -> 1 MB, CPU 0.0 %. Growth about 0.05 MB/min, i.e. flat, while this host ran its normal load (load average 30+, my stage overlay clone and walk of the live tree in progress). Old daemon: 5.6 GB after 34 h = about 2.7 MB/min, 23-34 GB near the end.
Reading: with the current flags (FileEvents on the repo root only, kernel exclusions for .cache/.git/tickets, history only on an explicit recent `--since`, otherwise now) one watcher costs fseventsd almost nothing in steady state. The 12:49 stop and 12:51 self-restart is consistent with fseventsd being jetsammed/crashing at 34 GB and not proof of watcher causation. Not excluded: a watcher restart with `--since` inside the 1800 s horizon replays history from fseventsd's logs, the one expensive path, and the daemon grows with volume-wide event volume (clone storms) independent of clients. No stage staged for the watcher because the evidence does not support one; if growth reappears with a single watcher, lower REPLAY_HORIZON_SECONDS 1800 -> 300 (one constant, `fsevent::within_horizon` test already exists) and re-sample.

## 5. Journal restored (13:05), JW1a green, JW1b
- The journal host was already respawned on demand before I acted: 71371 is gone, host 92670 (child of a repo command, 86051) owns `journal-host/lock` (owner.json pid 92670), `state.json` ready:true trust exact backend fsevents epoch f96fc618c84b63fc. Spawner: `startChangeJournalServiceV1` of any consumer (`connectChangeJournalV1`) starts the detached host (`⌨️main --host`) when no host heartbeat is fresh; no supervisor. Probe: created and removed a file in the repo, the epoch log grew 5816 -> 5924 bytes and contains the probe name twice. I killed nothing.
- JW1a green: lock tests 8 pass (incl. 5 new; the stale-owner test had asserted with `processRecordAliveV1(pid)` without start time, which is always alive, now compares with the start time), host test 1 pass. `journal/🧪️tests/🟦️.ts` fails in setup-sdk with ENOENT `.cache/nx/installation` (environment, not the change).
- JW1b: `RESIDENT_EXCLUDES_V1.rooted` drops the symlink `bazel-semio` (9th entry, silently dropped by `.take(8)`; FSEvents does not follow symlinks), docstring states the 8-path limit. New test `🧪️tests/🚫️excludes/🟦️.ts` with a Python oracle reading the source text: red 0 pass/1 fail (9 > 8), green 1 pass; `🧪️tests/⌨️command/🟦️.ts` 3 pass.
- Queue: JW1a/JW1b after UC1b, precheck OK, `head.py ... CS2a JW1a` run.
