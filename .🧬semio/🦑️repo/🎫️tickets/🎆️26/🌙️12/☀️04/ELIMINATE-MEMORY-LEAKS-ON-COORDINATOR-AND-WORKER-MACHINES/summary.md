# 🩸 Memory Leaks on Coordinator and Workers: Summary

Survey: `measurement.md`. Per-area reports: `cache-server-leak.md`, `replica-supervisor-leak.md`, `service-host-leak.md`, `daemons-leak-audit.md`, `unit-cache-leak.md`, `slice-pool-leak.md`, `watch-policy-change.md`.

## Root causes fixed

| Area | Root cause | Fix |
|---|---|---|
| Fleet-wide (warden, scheduler, agent, spool, graph, pool, worker, replica, peers, ~40 loops) | Hand-written abortable sleeps left one abort listener plus closure per turn on a process-lifetime signal | Shared `sleepUnlessAborted` (`⏳️async/🔔️event-wait`), swapped everywhere; replica supervisor uses the fixture-checked twin `bootSleepV1` |
| Fleet-wide (~30 sites) | `AbortSignal.any` composites built per request or turn from a long-lived signal stay alive in Bun after they fire | Shared `withDeadline` and `followAbort`; scans forbid per-call composites in replica and topology |
| Remote-cache server (8.6 GB, heap 7.7 GB at 1 h) | Per-entry meta objects and digest maps, no entry cap, full re-read per collection, unpruned claims/adopted/born/provenance, tombstones outside the budget, successor scan blocking handover (two heaps at once) | Compact typed-column index (2.5 → 1.1 KB per entry), budget-derived entry cap, counted liveness, pruning on every removal path, tombstones inside the budget, successor listens at once |
| Service host (3.1 GB, 13 h) | Per-guard watermarks started a sweep per write, overlapping lease reads, growing settled map, closed service never exited (held `gc.lock`), idle hosts kept alive by any grant on the machine, unbounded trace set | One cycle/sweep/walk per store, serialised lease reads, pruned settled map, exit ≤ 60 s after close, idle check counts own checkout's grants only, capped trace; plus the census/pin admission race |
| Unit-cache upload worker (1.0–1.75 GB) | Whole outputs read into memory, two copies per upload | Streams outputs from disk; build-script runs under the in-flight bound; 1 GB → 130 MB flat in repro |
| Replica supervisor (1.0–1.9 GB on every machine) | Blob tending scanned the manifest per want (+298 MB per round), vanished directories decoded ~870 k paths, unbounded verified-blob set, path book never shrinks | One-pass tending (+1 MB), byte-level vanished check, capped set, path-book compaction at 20 % dead (< 1.25 × live paths) |
| git fsmonitor daemon (0.4–2.1 GB) | Batch list truncated only on client queries; replica's own git runs pin it off | Replica stops it above 256 MB (schema bound, checked every 5 min) |
| Replica FSEvents watch | Watched never-replicated top-level trees and followed symlinks | Watch policy: replica unwatches `ticket-generated` and `build-output`; `lstat`, no symlinks |
| Slice-pool workers | Orphans after a killed service, late reaping, worker memory never reported | Worker ends with its pool connection, reaping on every finished load, computed limit for samples |
| Reaper | Unbounded registration table | Drops dead registrations once over 64 entries |
| OS renderer media import | `VideoDecoder` left open on configure/decode/flush failure; Tier 2 `<video>` kept its source | Decoder closed on every outcome (state-guarded); `<video>` drops `src` and reloads after the task |
| Coordinator fseventsd (6 MB → 3.8–6.4 GB at 100–145 % CPU) | Each replica published its ~1,000-file code snapshot to the store inside a 10 s `Promise.race`; over the share the copy takes longer, so the race reported a stall while the copy kept running, `shared` stayed false and the next retry (≤ 30 s) started another full copy. Workers piled up overlapping copies (121 → 299 `.tmp-<origin>-*` directories in `bootstrap/code`), and the FSEvents census (`fsevents-census.swift`) showed them as the largest event source on the coordinator | Publication, its verification and pruning run under the store guard's `turn`: one walk at a time, `beat()` per file keeps a progressing copy alive, abandonment aborts its signal so the copy stops at the next file and removes its temporary directory; no new walk while the guard is not `ok`. Fixture `publicationProgress` checked against the Python oracle |
| Coordinator swap 55.8 → 61 GB (12-05 afternoon) | Footprints (`top`), not resident sets: Spotlight `mds_stores` 264–273 GB and `fseventsd` 51–57 GB, almost all compressed or swapped; repo processes ≤ 5 GB each. Spotlight had indexed only 45 items changed in 24 h: the publication flood (and live worktree churn) left `mds` drowning, and fseventsd buffers every event `mds` has not consumed. The warden could not see it: the native footprint call is refused for root/system daemons, so it measured fseventsd at its 2.7 GB resident set, and its only answer to pressure was to suspend repo work | (1) The store is excluded from Spotlight: `seedV1` writes `.metadata_never_index` into the store root (the convention already used for `.cache`, lanes and overlays); the live store is marked. (2) New `🩻️system-daemons` module (schema, fixture, Python oracle, Ajv, live `top` vs native footprint check): reads every large process footprint with `top` once per 5 min, flags Spotlight/FSEvents daemons ≥ 4 GB as runaway, and the warden shows them as `daemons` in its state and mirror and writes bilingual lines with the restart command. In enforce mode it restarts them itself through `sudo -n killall` when an administrator has allowed exactly that (never prompts, at most once per hour per daemon); otherwise it reports the one-time sudoers grant |
| Production self-check under load | The smoke boot inside `self-check` had a fixed 60 s, while the restart check gives the child 180 s doubling per retry: under sustained load a machine refused good code on every retry | `self-check --boot-seconds`; the restart check passes two thirds of its own timeout |
| Readiness supervisor watchdog (g1-m05 silent since 09:50) | A store write that hangs on the network share (temp file written, rename never settles) keeps that file's slot in `createReadyStoreWriterV1` forever, so `ready.json`, `memory.json` and `sidecar-code.json` stop; the beat thread and event loop stay alive, so the launcher and agent judged the child `busy` and never restarted it, leaving its 9.4 GB `dependencies` stage unwatched | `readyRestartDecisionV1` restarts a busy child whose record stayed silent for `wedgedPublishMilliseconds` (15 min, schema) while the store answered the watcher's own read, with a bilingual `wedged` notice; fixture `📋️wedged-publish.json` checked against the Python oracle (`🐍️.py --decide`) |

## Live verification (coordinator, 04:17–05:30)

- Cache child: three generations (restarts from code edits), heap 0.1–1.75 GB within its 2 GiB soft bound, index flat at 557–560 k entries (cap 891 k); before: post-GC floor 0.4 → 3.2 GiB in 15 min and 7.7 GB at 1 h.
- Replica supervisor: 1.07–1.50 GB over 43 min, no upward trend.
- Service host: the closed 3.4 GB child (pid 34178) ended; launchd starts a fresh service on demand.
- Workers (05:00, `🗑️generated` snapshot): unit-cache processes 42–149 MB (were 1.0–1.75 GB).

## Fleet series (all 17 reporting machines, 06:03–07:09, every 5 min)

Scripts: `fleet-snapshot.py` (one row per machine from the warden mirrors), `fleet-series.sh` (14 rounds), `fleet-trend.py` (first/min/max/last per machine and process kind).

- fseventsd on the coordinator: restarted with `sudo killall fseventsd` at 06:40 (was 5.8–9.1 GB, 1 d 20 h old); afterwards 4–10 MB for 25 min with the new watch policy. On workers it rises and falls (g1-m07 5748 → 753 MB, g1-m11 7227 → 3959 MB): event-burst buffering that is returned, not monotonic growth.
- Coordinator swap 49.8 GB → 4.3 GB, warden level `guard` → `calm`.
- Replica supervisors: 0.9–2.0 GB sawtooth on every worker, each generation reloaded within ~60 min; generations started after 06:40 stay within 1.0–1.8 GB with no trend.
- Service hosts: 0.2–0.9 GB, restarting (idle exit); one single-sample 18 GB `--eval` spike on the coordinator at 06:54, gone at 06:59.
- Slice-pool workers: 0.4–5.7 GB within one load, ended with the load (see `slice-pool-leak.md`: one process per load, bounded by the plan guard).
- Unit-cache upload workers: 38–330 MB everywhere.
- g1-m03 swap 18.8 → 25.3 GB: the macOS `VTDecoderXPCService` (system video decoder) holds 61 GB. The only repo code that decodes video is the OS renderer's media import, which leaked platform decoder sessions: a `VideoDecoder` per sampled frame was closed only on success, and the Tier 2 `<video>` kept its source after capture. Both now release on every outcome (tests in `📣️command-categories-and-dispatch`). The 61 GB service on g1-m03 ends when the browser or app that started it on that machine is quit. g1-m02 swap 33 GB: no repo process above 1.7 GB there (fseventsd 2.7 GB, ChatGPT 2.1 GB); swap from the former leaks is released only as processes restart.

## Long series (all reporting machines, 07:20–10:18, every 5 min, 36 samples)

- Coordinator fseventsd 4–10 MB for 3.5 h after the restart.
- g1-m03 `VTDecoderXPCService` 63 → 76 GB, then gone (230 MB at 10:18): it was driven by a desktop app on that machine (pid 1269 started at login beside ChatGPT, no browser among its heavy processes), not by repo code. The media-import fix is still proven against the pre-fix logic by `decoder-close-regression.ts` (pre-fix: 3 of 4 decoders left open on failures; now 0).
- Replica, service hosts, unit-cache: sawtooth with restarts on every machine, no monotonic growth over 3 h.
- Coordinator `--eval` spikes (up to 17 GB) are the evaluated child of `repo show projects`, one graph-building command that runs > 20 min with a 1–17 GB sawtooth: a heavy command, not a retained leak; it ends with the command.
- g1-m05 (Windows) bun groups 2.7 → 6.0 GB in steps, one 45 GB sample at 09:27: not attributable, because the warden's Windows process walk had no command lines (only `bun.exe`), so no repo process was classified there and the mirror had no `tree`. Fixed: the walk now reads each command line through `NtQueryInformationProcess(ProcessCommandLineInformation)` (layout in the native-memory schema, fake-kernel test against the Python struct oracle), `HostProcessRowV1` carries `command`, and the warden classifies Windows rows by it. Takes effect when g1-m05 reloads the warden.
- g1-m09 has not reported since 2026-11-14 (offline); g1-m18 reports again.
- g1-m05 stopped publishing `memory.json` at 09:50: its sidecar `ready` (pid 73716, the mirror writer `createReadyMemoryMirrorV1`) last wrote at 09:50:19 (ready.json on attempt 200 of the failing `dependencies` stage; its `memory.json.73716-15c.tmp` is stranded), so its series values after 09:50 are stale, not flat. Still stale at 11:36 after a 1 h wait: the sidecar did not recover on its own.

## Second series (all reporting machines, 13:02–15:57, every 5 min, 36 samples)

- With the first series this is about 6 h of 5-minute evidence on every reporting machine. Again no repo process grows monotonically: replica, service hosts, unit cache and slice pools saw-tooth with restarts (slice pools 0.3–5.8 GB within one load, ended with the load).
- Coordinator fseventsd 6 MB throughout (restarted 06:40; ~9 h flat). Coordinator cache sidecar 2.5–6.3 GB RSS swinging within a minute and returning (transfer buffers above its 2 GiB heap bound), not growing.
- Coordinator (`g1-server`) "service host" peaks 5–20 GB are the `--eval` child of `repo show projects`, started every 15–20 min; each child ends with its command and the next starts at ~0.2–1 GB. Heavy, not retained.
- Worker fseventsd still rises and falls (g1-m07 4385 → 1134 MB, g1-m12 5041 → 2824 MB, g1-m16 901 → 4291 → 2934 MB): buffering, still worth a root restart per worker.
- g1-m05 (Windows) is attributed: once its supervisor came back (records at 14:56) the warden tree carried command lines. The bun group is the Codex desktop app's own bun runtime (`…\Packages\OpenAI.Codex_…\semio\runtimes\bun\…`) running dev servers with Vite/esbuild children (1851, 1080, 798, 708 MB): per-session agent dev servers on that machine, not repo daemons. Level `calm`, 18.5 of 64 GB available.
- The wedged-publish fix ran live on g1-m05: `ready-wedge.json` at 15:54 says, in both languages, that supervisor 14524 was ended because its store writes were wedged although the store answered. Store writes from g1-m05 keep wedging (stranded `.tmp` from pids 54868, 69624, 64332 between 14:01 and 14:56): that machine's link to the share hangs repeatedly; the supervisor is now restarted instead of staying silent.

- Swap at 16:00: g1-m02 33 GB → 2.6 GB (released as processes restarted); g1-m03 last reported 1.0 GB (its mirror is stale since ~09:37). Higher now on g1-m07 (21 GB), g1-m16 (18 GB), g1-m13 (6.7 GB, level `danger`): on these 16 GB workers the largest holders are not repo processes (ChatGPT 8.4 GB on g1-m13, 5.4 GB on g1-m16; 11–14 GB of other non-repo apps per machine); repo processes there are 0.4–1.9 GB each and flat over both series.

## g1-m03 back (21:00–21:30, 7 samples)

- g1-m03 was off from ~09:35 and published again at 21:00 (`wait-offline-machines.sh 600`). Level `calm`, swap 221 MB, 6.9 of 16 GB available. Repo processes bounded: replica 0.9–1.6 GB (restarted), service host 0.3–0.8 GB (restarted), unit cache 35–40 MB, boot shell 1.4–2.1 GB fluctuating, slice pool 0.5–3.5 GB within one load. git fsmonitor reached 307 MB and was gone at the next check (256 MB bound working). Largest non-repo holder: ChatGPT 1.9 GB.

## Overnight check (2026-12-05 07:32, one snapshot ~15.5 h after the second series)

- Every reporting machine's repo processes are in the same bands as on 12-04: replica 0.94–1.65 GB, boot shell 0.96–1.67 GB, service hosts 0.30–0.75 GB, unit cache 32–113 MB, slice pools 2.6–3.7 GB only where a load runs; no process grew past its earlier range overnight. Worker fseventsd still varies (g1-m01 4.2 GB, g1-m11 2.7 GB, others below the report threshold).
- `wait-offline-machines.sh` now takes the machines to wait for (default `g1-m09`); g1-m09 did not report during the 10 h wait (21:32–07:32).
- Coordinator fseventsd (same pid 31607 since the 06:40 restart on 12-04): 6 MB through 15:57, 3.8 GB at 07:32, 3.1–5.1 GB over `sample-fseventsd.sh 30 60` (07:39–08:08) at 100–145 % CPU. `fsevents-census.swift 60 4` counted 35,471 events/min, the store the largest source (10.5k); at depth 7 it was dozens of `bootstrap/code/.tmp-g1-m08-*`, `.tmp-g1-m11-*`, `.tmp-g1-m14-*` directories, 500–1,000 events each. Cause: the code-snapshot publication loop (see Root causes). Agent tree copies under `~/.l` add to the flood but are not the growth driver.

## Fleet series after the final fixes (2026-12-05 14:33–15:03, 7 samples)

- 16 of 18 reporting machines run the warden with the system-daemon watch (code `79bbea93`); its new `daemons` field names the remaining runaways: fseventsd on g1-server 70.6 GB, g1-m11 30.7 GB, g1-m01 21.5 GB (each machine's own buffering; enforce-mode workers already try `sudo -n killall` and are refused until the sudoers grant exists). No machine reports a runaway Spotlight.
- Repo processes are bounded on every reporting machine: replica 0.9–1.8 GB, boot shell 0.9–2.0 GB, service hosts 0.2–0.8 GB, unit cache 47–272 MB, slice pools only during their load. The one excursion, g1-m01's replica at 3.9 GB, was a fresh child 269 s after its restart: per-minute samples fell to 1.5–1.8 GB within two minutes and stayed there (boot catch-up peak, not growth).
- g1-m13: replica segment, attestation, readiness and warden mirror all stopped together at 07:05–07:14 after a `danger` memory record (compressed memory +1.5 GB/min); it answers ping, so its kernel runs, but nothing reaches the share: the share mount is wedged there (as on g1-m05), which no process on it can undo; remount or reboot on the machine.

## After the coordinator fseventsd restart (15:43, sampled to 16:15 by `await-fseventsd-restart.sh`)

- Swap 71.5 GB → 2.0–3.0 GB within minutes and stayed there; fseventsd dropped out of the 40 largest processes.
- Spotlight `mds_stores` (restarted ~14:30) re-indexes from scratch: 88 MB → 11 GB by 16:15, about 0.5 GB/min, with ~199k worktree files in its index. The worktree changes continuously (live replication), so Spotlight on the worktree keeps rebuilding the same backlog; the warden watch flags it at 4 GB. A folder-level `.metadata_never_index` test was inconclusive (Spotlight indexed neither the marked nor the unmarked test file during the reindex). The worktree needs the Spotlight Privacy entry.

- 18:23 (`await-fleet-actions.py`): the same `mds_stores` (pid 7911, 4 h old) came back down by itself, 12 GB at 16:22 → 9.0 GB (warden) → 3.8 GB; coordinator swap 4.5 GB, swap files shrunk to 6 GB. The post-restart growth was a catch-up the index returns, not monotonic growth. Workers: g1-m01 fseventsd 21.5 → 22.5 GB, g1-m11 30.7 → 31.7 GB (pre-fix buffers, still need a restart); g1-m13 silent 11 h; g1-m09 absent.

- g1-m13 rebooted and published again at 18:51 (swap 0). 30-min series (7 samples): replica 0.92–1.19 GB, boot shell 1.38–1.71 GB, service host 0.26–1.28 GB back to 0.45 GB, slice pool only during its load: bounded. g1-m04 (Linux) at level danger from 8.9 GB of old swap with 10.5 of 15.8 GB available and normal pressure; its largest repo process is the replica at 1.06 GB.

## Open

- Coordinator now: `sudo killall mds_stores mds fseventsd` returns ~60 GB of swap at once (launchd restarts them; replica watchers survived the fseventsd restart on 12-04). To let the warden heal this alone on every macOS machine, allow it once with `visudo`: `<user> ALL=(root) NOPASSWD: /usr/bin/killall mds_stores, /usr/bin/killall mds, /usr/bin/killall mdworker_shared, /usr/bin/killall fseventsd`, and run the warden in `enforce` mode (the coordinator's warden is in `observe`). Folder-level `.metadata_never_index` is only reliably honoured at volume roots, so the worktree (≈212k indexed files, live churn from the fleet) and agent mirrors under `~/semio-wave-sp` stay indexed until they are added to Spotlight's Privacy list (System Settings, admin) on each build machine.
- g1-m13: answers ping (192.168.178.184) but has written nothing to the store since 08:58 (memory record 07:04, repo processes normal then); SSH is closed, so it needs a look on the machine (share mount or replica wedged, like g1-m05).

- Final tests (12-05 afternoon, `repo test-file`): resilience 27/27, replica `🛟️boot.ts` 24/24, `🩻️system-daemons` 6/6 (Ajv, Python oracle, live `top` vs native footprint), warden daemon loop 3/3. The earlier failures were fixed limits at load 50–100 (yield ticks, guard 50 ms, 60 s smoke boot) and the live tree changing under the seal copy (the incident test now retries like production); all now stretch with the measured load. A concurrent rewrite of the daemon policy (5 s timeout, PATH-resolved `sudo`/`killall`) was restored to 30 s and absolute paths.
- Live 13:00–14:40: `mds_stores` went 264 → 284 GB, then was restarted by the system (new pid, 876 MB); `fseventsd` (pid 31607, 1 d 8 h) 51 → 69 GB and swap 55.8 → 71.5 GB: it keeps everything it buffered for the drowned indexer until it is restarted.
- Publication-loop fix tests (12-05): resilience suite 26/27 (the new `publicationProgress` case passes; the one failure is the 1 ms-interval yield timing test at load 54), Python oracle ok; replica `🛟️boot.ts` 23/24 twice, including both publication tests. The one failure is the incident test, whose `self-check` gives the throw-away daemon 60 s to attest: `smoke-boot.ts` boots that daemon from the live code in 37.7 s at load 55, so at load 100+ the limit is exceeded by host load, not by the change.
- Live at 12:22 (1 h after the fix): `.tmp-*` copies 299 → 44, at most 11 per machine and none piling up within the 1 h prune window; coordinator fseventsd 6.4 → 2.7 GB at load 54.
- Code-snapshot publication fix takes effect as each machine's replica reloads its code; until then copies keep piling up (299 `.tmp-*` at 12-05 12:00, coordinator fseventsd 6.4 GB). After the reload, pruning removes the stale `.tmp-*` directories and a `sudo killall fseventsd` on the coordinator resets what was buffered; check with `ls -a /Users/Shared/semio-store/v1/bootstrap/code | grep -c '^.tmp-'` and `sh sample-fseventsd.sh 10 60`.
- fseventsd on the macOS workers (0.75–7 GB, fluctuating): a root restart (`sudo killall fseventsd`) on each worker resets what accumulated before the watch-policy change; the coordinator is done.
- Service hosts started from old captured snapshots (up to 4500 min old on workers, 300–550 MB each, steady) keep running until ended or rebooted; new ones exit when idle.
- Worker swap: g1-m02 released on its own (33 → 2.6 GB); current pressure on g1-m07, g1-m13 and g1-m16 comes from non-repo desktop apps (ChatGPT and others), which their users must close.
- g1-m05: its share writes hang every few minutes to an hour (network or SMB on that machine); the supervisor now recovers by restart, but the link itself needs a look at that machine.
- g1-m09: offline since 2026-11-14 (still silent at 2026-12-05 07:32); not checkable until it is switched on (then run `sh wait-offline-machines.sh 180 g1-m09`).
- Pre-existing warden test failures (not from this ticket): 3 swap/compressed-depth decision tests in `🛡️warden/🧪️tests` disagree with their fixture and Python oracle.
- Tests not runnable here: suites importing the shared test-suites module fail to load (pinned Bun resolves into the vanished `~/.l/3f08/boot-LP1`); file-event tests fail because FSEvents is saturated; some suites time out under load 60–100 and pass with longer limits.

## Long-lived `bun --eval` processes (19:49–20:05, Dec 5)

These are individual `repo` commands. Each one is the captured-loader transport (`🔏️closure/🍞️bun/🚚️launch/🟨️.mjs`), started either by the resident daemon's warm pool (`🏡️resident/🏊️delegate`, one command per worker) or by the sealed runner (mostly `cargo test` wrappers). The warden governs them as `bun-eval` subjects. `eval-growth-census.py` sampled 33 of them across the fleet 4 times, 5 minutes apart:
- Every process fluctuates by -119 to +173 MB within 180–850 MB.
- The longest (g1-m16, 21 h, about 19% CPU, a long command) went 518 → 534 MB.
- Count per machine is 1–6, which matches the active agent work. No growth and no accumulation: not a leak.

## g1-m05 (Windows) mirror stall

The readiness supervisor and the warden stopped writing to the share at 18:55. The launcher's wedge detection (`ready-wedge.json`, 103 missed beats) ended the stuck supervisor at 19:46. A fresh warden (pid 18580) has written `memory.json` again since 19:52: level calm, 36.8 GB free of 65 GB. The machine self-healed without manual action.
