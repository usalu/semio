# fseventsd growth, round 2: the native watcher replays hours of history

## Verdict

The replica daemon is no longer the problem. The culprit is `semio-repo-watch serve` (pid 47011, child of the detached change-journal host pid 47009, `repo service` graph reads depend on it). It is an FSEvents client that, on every `UserDropped`, and on every start with a stale `--since` cursor, asks `fseventsd` to replay the volume history from a far-back event id. Each such replay makes `fseventsd` read hours of history from its log: about one core and gigabytes of memory per replay, and the flood drops the client again, which starts the next replay.

## Evidence (no root)

* Unified log (`/usr/bin/log show --predicate 'process == "fseventsd"'`): in 6 h every one of the 492 `USER DROPPED event to pid` lines is for pid 47011. They come in storms (for example 100 in the minute 06:51, 94 at 08:10, 55 at 10:53, 42 at 12:39). Every drop is followed by `fsevent_add_client` for the same pid, so the stream is re-created each time. Between 09:33 and 09:43 pid 47011 created 40 to 80 FSEvents clients per minute (about 560 in ten minutes) without a single drop line.
* The replica daemon (pid 5653) creates its roughly 30 watchers once at start and then nothing. Other pids in the log are my own measurement processes.
* Event rate of the new replica layout: 25 top-level recursive watches for 20 s and 45 s: 1 and 5 events in total (`.🧬semio` tickets, `✏️s/🔌️plugins/📕️norm/🗿️artifacts`). `.cache` itself currently produces 6 events per second (`.cache/f/*` heartbeat files), the 250 per second of the first audit was a build. No nested `target`, `node_modules` or `.test-sandbox` exists within four levels of the watched top-level directories. `units` (8.9 MB) is quiet.
* Replay cost measured with my own FSEvents client (`replay-probe.c`, same flags and 8 exclusion paths as the host, stream started `since` an event id N hours back, 20 s):

| since | events delivered | `historydone` in 20 s | UserDropped | fseventsd RSS (before, after) | fseventsd CPU in 20 s |
|---|---|---|---|---|---|
| 1 h | 3 716 | yes | 0 | 2.3 GB, 1.7 GB | 10 s |
| 6 h | 13 618 | yes | 0 | 1.7 GB, 5.2 GB | 17 s |
| 16 h | 11 168 | no | 61 | 5.2 GB, 5.6 GB | 29 s |

  The real binary behaves the same: `semio-repo-watch watch --since <16 h old id>` took about 60 s until `history-done` and kept `fseventsd` at one core; it is the host's resume point that reaches that far back.
* Why the host reaches back: `fsevent::resume` returned the stream's start id (the host runs 16 h) whenever fewer than 8 callbacks had been delivered, and the oldest of the last 8 callbacks otherwise. A quiet stream (everything big is excluded) delivers a callback only every few minutes or hours, so both points are ancient. The restart path has the same problem: the supervisor passes its last delivered cursor as `--since` and that cursor is as old as the last event.
* Process facts: `lsof` shows FSEvents streams only as ancestor directory descriptors of 47011 (watch root flag), no Mach ports without root. The journal host's stderr is `/dev/null`, so the reason of the 09:33 storm (a restart loop of the hub root) is not recoverable; it replays on the same path.
* Other candidates checked and cleared: capacity warden, sidecar and fleet agent (pids 81200, 2303/71851, 71357) hold no FSEvents streams; the MCP launcher `dev mcp stdio os` (44835) and the service host's bun generations use `semio-repo-watch` through the journal and no `fs.watch` of their own; Bun creates one FSEventStream per `fs.watch` call (about 30 `add_client` lines at the replica start), once. The 9th exclusion `bazel-semio` is dropped natively by `take(8)` (FSEvents allows 8) and filtered in userspace afterwards, which is harmless because the symlink is not followed.

## Fix

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs` (and the pin `🔣️.json`: sha256 and bytes):

* `fsevent::resume(trail, capacity, start, aged)`: a resync never resumes before `aged`, the last event id of 300 s ago (`FSEventsGetLastEventIdForDeviceBeforeTime`, seconds since 1970; the CFAbsoluteTime reading returns 0). A busy stream keeps its 8-callback margin, a quiet one is bounded to five minutes of history.
* `fsevent::within_horizon(since, floor)`: a start with `--since` replays only when the cursor is not older than 1800 s; an older one starts from now and reports `"replay":false`, so the supervisor already declares the loss (`onLost("", "restart")`) and the journal rescans, instead of making `fseventsd` replay hours.
* Tests (`cargo test` style unit tests in the same file, 15 pass with `rustc --test`): `a_quiet_stream_never_replays_further_back_than_the_aged_event_id`, `a_start_replays_only_cursors_within_the_horizon`, and the existing `replays_resume_behind_the_trail_and_never_before_the_start` with the new argument. Live check with the new binary: `--since` a 16 h old id answers `ready ... "replay":false` at once and `fseventsd` stays idle; a 1 min old id replays (`replay:true`, one batch, `history-done`).
* The binary of the new pin was installed by hand at `.cache/b/t/m/repo-watch/0478ba7baadb3d69/semio-repo-watch` (built with the host `rustc -O` from the same source; `repo tools list` now says `provisioned`) because the registry's cargo is not set up on this host (an earlier `repo tools setup all` started the dependency funding and was cancelled, nothing was installed by it).

## Not done and why

* The running watcher still has the old code. Pid 47009 (journal host, `ppid 1`, detached, respawned by clients on demand) is not a launchd job and not under a supervisor, so I did not terminate it. A SIGTERM of 47009 makes the next `repo` client spawn the host again, and it will then find the new binary. The launchd jobs (`tech.semio.fleet.replica`, `tech.semio.repo.service.*`) were not touched.
* fseventsd trend: before my work 14 GB RSS / 13 GB compressed; now 14 GB / 12 GB (reading at the end, with my own replay experiments included). It does not shrink without `sudo killall fseventsd` (see appendix of `🔎️fseventsd-growth.md`). Re-measure after restarting 47009 and fseventsd.

## Inputs kept in the ticket folder

`replay-probe.c` (FSEvents replay probe: `clang replay-probe.c -framework CoreServices -framework CoreFoundation`; args root, hours back, seconds, exclusion count, output file), `rate.mjs` (per top-level directory event rate), `rate-cache.mjs` (event rate by prefix of one tree).
