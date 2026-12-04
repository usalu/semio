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

## Open

- fseventsd on the macOS workers (0.75–7 GB, fluctuating): a root restart (`sudo killall fseventsd`) on each worker resets what accumulated before the watch-policy change; the coordinator is done.
- Service hosts started from old captured snapshots (up to 4500 min old on workers, 300–550 MB each, steady) keep running until ended or rebooted; new ones exit when idle.
- Worker swap: g1-m02 released on its own (33 → 2.6 GB); current pressure on g1-m07, g1-m13 and g1-m16 comes from non-repo desktop apps (ChatGPT and others), which their users must close.
- g1-m05: its share writes hang every few minutes to an hour (network or SMB on that machine); the supervisor now recovers by restart, but the link itself needs a look at that machine.
- g1-m09: offline since 2026-11-14; not checkable until it is switched on (then rerun `sh wait-offline-machines.sh 180`).
- Pre-existing warden test failures (not from this ticket): 3 swap/compressed-depth decision tests in `🛡️warden/🧪️tests` disagree with their fixture and Python oracle.
- Tests not runnable here: suites importing the shared test-suites module fail to load (pinned Bun resolves into the vanished `~/.l/3f08/boot-LP1`); file-event tests fail because FSEvents is saturated; some suites time out under load 60–100 and pass with longer limits.
