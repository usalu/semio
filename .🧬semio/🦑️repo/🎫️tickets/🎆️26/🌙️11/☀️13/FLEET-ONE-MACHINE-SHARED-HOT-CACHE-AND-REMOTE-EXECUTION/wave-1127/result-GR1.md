ready to land: /Users/ueli/semio-wave-sp/1207/GR1/a (GR1a, precheck OK, queued at line 1, no deps)

# GR1: a warden-killed graph refresh backs off per reason and is sized from its measured peak

## Problem
After the host warden SIGKILLs the graph refresh (status 137, warden cancel record), `runWantedServerV1` held off 180 s (`refreshQuietMilliseconds`) and started the same `repo show projects` again with the same default grant (2-4 GB) against a real need of 10-21 GB: 6 kills in 3 h, each a critical-memory episode. The numbers it needed (`peak footprint N MB` in read.log, the warden record) were never used.

## Fix (schema first)
- Schema `🪪️graph-state/🙋️wanted/🧬️schema/🔣️.json`: `Server.refreshBackoff` (per reason initial / factor in basis points / maximum: memory-kill 30 min x2 up to 6 h, killed 15 min up to 4 h, overrun 15 min up to 4 h, stalled 10 min up to 2 h, too-long 30 min up to 4 h, failed 3 min up to 1 h, i.e. the old behaviour for ordinary failures), `Server.readSizing` (margin 11000 bp, min 2048, max 32768, step 256), `ServeState.backoff` + `ServeState.peakMegabytes` (persisted across restarts), texts `backedOff`, `sizeDeferred` (en/de).
- `🙋️wanted/⏱️backoff/🟦️.ts` (new, pure): `classifyReadFailureV1` (warden record of the read's process tree = memory-kill whatever the status; else the server's own stop; else 137 = killed; else failed), `backoffDelayMillisecondsV1` (exact integer arithmetic), `nextRefreshBackoffV1` (count continues while the reason is the same), `readSizeMegabytesV1`.
- `🛠️server/🟦️.ts` (`runWantedServerV1`): a failed refresh sets the backoff (no refresh starts, no fleet claim is taken, before `untilMs`); every read (request or refresh) is started with `readSizeMegabytesV1(peak)` passed to `infer` as the 4th argument; a refresh whose size exceeds the free memory of the host waits and says so once (`sizeDeferred`) instead of starting under a lie; a read that ends well clears the backoff and replaces the peak by the one it measured (0 if none). A request read keeps its priority: only the existing 3-min hold, no exponential backoff, but the same sizing. Both fields are saved in `serve-state.json` and loaded by the next process of the same owner/platform.
- `🔭️read/🟦️.ts`: `graphReadCommandV1` puts `repo capacity run --memory=<sized> --lang=<l> --` in front of `repo show projects` when a size is known (the gate books, queues or refuses exactly that memory; `SEMIO_LEASE_PRIORITY` of request/refresh is unchanged); `graphReadLogPeakMegabytesV1` scans the log for `peak footprint N MB`; `settleGraphReadV1` adds `cause` and `peakMegabytes` (max of log peak, tree samples of the follower, warden record `megabytes`) to every ended read, for started and adopted reads (`cancels` port, default `readHostWardenCancelsSinceV1` filtered by pid/ancestors = runner or read pid).
- `🕸️graph/🟦️.ts`: `infer` forwards the size as `memoryMegabytes`.
- `🧪️tests/🔁️resume/🟦️.ts`: the literal state gets the two new required fields.

## Proof
- Red: stage `1207/GR1/a0` (tests only, live code): `Cannot find module '../../⏱️backoff/🟦️.ts'` and `Export named 'graphReadCommandV1' not found`.
- Green: stage `1207/GR1/a`: `🪦️kill` 5 pass (fake runner exit 137 + warden record -> `cause memory-kill`, peak 21256 from log/20568 from record, started behind `capacity run --memory=23552`; 137 without record -> killed; ordinary failure; chunk-boundary log scan), `⏱️backoff` 8 pass (fake runner 137: second refresh not before first failure + 30 min, asked 23552 MB = ceil(21256 x 1.1) rounded to 256, third wait 60 min; restart keeps backoff and size; success clears; host too tight -> deferred, single notice; request read sized, ignoring a far-future backoff), sidecar suite 9 pass, wanted suite 9 pass; with file args: 🛠️server 19, 🔁️resume 4, 🔭️adopt 3, read 20, overrun 6 pass; `stage typecheck` passed (50 files).
- Independent oracle: `🧪️tests/⏱️backoff/🐍️.py` (python3 -I, `fractions`, reads the numbers from the schema, not from the code) computes delays (18 rows), sizes (9), classes (7) and a 6-step sequence; the test requires fixture == code == model.
- Precheck on the live queue: `GR1a OK` (N=12).

## After landing
- The graph server must restart to pick the code up (restart-on-code-change of the sidecar does this); the first refresh then runs unsized (peak 0), the first measured peak (kill or success) sizes the next one. If the host cannot carry the size, the refresh waits and the log says `the next refresh waits: the host has N MB free and the read is sized M MB`.
- Not exercised live: the nested `repo capacity run --memory=N -- repo show projects` under the real gate (the stage test uses a fake `repo`); watch the first sized read in read.log.
- Open: backoff applies to refreshes only; a request read killed repeatedly is still retried every 3 min (priority kept by design).
