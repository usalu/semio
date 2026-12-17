# Served stall: the heartbeat kept the stall rule alive (CLN, flight 89)

## Symptom
Two commands (RCU `repo cache gc --area` 30 min, automatic `repo run repo-mcp:install` 80 min, lane repo-74330, reinstall.log from line 146600) sat at 0 percent CPU after `source.served`. The log shows only `[repo] still working after N s; last phase started: source.served` and `[repository:command] still running after N s`, no capacity wait line, no stall notice, until a SIGTERM killed it (exit 137, line 147264).

## Wait point
The parent runs the sealed implementation as a child (`🏛️sealed/📥️execution/🟦️.ts`, label `repository:command`). The child printed nothing for 80 min; the door could only name its own last phase (`source.served`), never what the child waited for.

## Root cause (shared by both commands)
Every Script process runs the stall watchdog (`🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts`: 10 min without progress, then 30 min of idle child tree CPU, then children stopped and exit 124). `observeScriptProcessOutputV1` counts every byte written to stderr, stdout or console as progress. The process writes its own liveness lines through the same stream every 5 to 30 s: the door's `[repo] still working after N s` and the owned execution's `[label] still running after N s`. Each heartbeat renewed `lastProgress`, so `idle < stall` held forever and the rule that exists for exactly this case (a child parked at 0 percent CPU) never fired. A wedged child plus a heartbeating parent is immortal; the 4 h wait ceiling does not apply because no declared wait was open.

## Fix (test first)
- Schema `🐕️watchdog/🧬️schema/🔣️.json` Policy: `heartbeatPatterns` (door and owned-execution heartbeat, en and de, plus `[watchdog]` notices) and `quietMilliseconds` 120000; new Notice `quiet` (en/de).
- `isScriptProcessHeartbeatTextV1`: a chunk made only of heartbeat lines is not progress (stderr, stdout and console wrappers). `scriptProcessProgressAgeMillisecondsV1` reads the age.
- `onQuiet` of `startScriptProcessWatchdogV1`: after 2 min without output while children live, one notice per quiet episode names the idle time, the child pids and when the process stops them (10 min no output plus 30 min no child CPU); wired in the envelope (`🏃️process/🟦️.ts`) via `scriptProcessQuietNoticeV1`. The notice is itself no progress. Ctrl-C cancels at any time.
- Tests (watchdog tests): patterns equal the real door and owned-execution lines and agree with Python `re` on 5 non-heartbeat lines; heartbeats do not reset the progress age, real lines do; quiet notice once per episode, both languages, pids, stop times.

## Verified
The two new tests and four older watchdog tests pass alone (bun, filtered). The full file is timing-based and fails under the current host load (load around 100), including old tests; run it in a quiet window.

## Not done
- SIGTERM of a root door that waits on a child (FLY83 flight 89 item 1, native door): left to FLY83.
- Live reproduction: none came again, so `sample`/`lsof` could not name the child's own syscall. After this fix a recurrence ends itself in 40 min and says what it waits for after 2 min.

## Follow-up: injected clock and wait state (cln-watchdog-clock)
- The watchdog module runs on a `ScriptProcessClockV1` port (`now`, `every`, `after`, `sleep`); `realScriptProcessClockV1` is the default, `useScriptProcessClockV1(clock)` swaps it (and forgets progress, waits and episodes) and returns the restore. Every `Date.now`, interval and timeout of the module (progress, waits, episodes, sampler, watchdog, termination grace, owner watch, waiting delay) goes through it.
- The watchdog test file runs on `createVirtualScriptProcessClockV1` (`🧪️tests/🕰️virtual/🟦️.ts`: time moves only on `advance`, timers fire in due order). 19 tests pass in 3.7 s under host load about 100, with exact limits (grace 29 vs 30 ms, quiet at 40, progress age 60/0). Only tests of real children and the SIGINT subprocess oracle still use real time.
- Wait state: `🐕️watchdog/🔬️wait-state/🟦️.ts` reads, without disturbing the child, Linux `/proc/<pid>/{status,wchan,syscall,stack}` where readable and macOS `ps -o stat=,wchan=,comm=` plus the top 24 lines of `sample <pid> 1`; schema `WaitState` (Policy `waitState` bounds). The quiet notice now also writes one `[watchdog] wait-state {json}` line per child (first 3) to stderr, i.e. into the run's output.log, asynchronously, and these lines are no progress. Tests: Linux and macOS recordings, null readings, bounded lines, run-record lines, and a real parked child checked against Python `ps`.

## Follow-up: relay tests on the clock port and on events
- The clock port gained `monotonic` (real: `performance.now()`); the admission-wait ledger (`beginAdmissionWaitV1`, `admissionWaitedMillisecondsV1`) reads it. `withCreditedBodyBudgetV1` takes an optional clock (`monotonic`, `every`; default the real ones).
- Relay tests (`🧪️tests/🔁️relay/🟦️.ts`) now run in virtual time: the in-process relay test with exact credits (30, 20, 0 ms); the process tests still cross a real pipe to real children, but the child writes `TICK <ms>` on stderr where it would wait or work (env `SEMIO_TEST_VIRTUAL_TICKS=1`) and the parent moves the virtual clock at that point of the stream, in order with the admission-wait records (the middle process forwards its grandchild's ticks). 8/0 in 0.3 s, three runs; credited-budget tests 3/0; watchdog file 19/0.

## Follow-up: file-event budget (cln-fsevents)
- Cause of the 7 to 9 GB fseventsd: the upload worker caused three or more file events per job write (temporary file, rename) at every retry and every deferral, plus one marker file per settled key, for a spool of up to 262144 jobs. fseventsd logs every change of the whole volume and cannot be told to skip a directory (only a volume carries `.fseventsd/no_log`), so a separate directory does not help; only fewer events do.
- Shared module `🧮️event-budget` (fleet): sliding-window ledger (`spend`, `force`, `used`, `waitMilliseconds`), schema row `Policy.fileEvents` (900 events per minute, window 60 s, costs rewrite 3, remove 1, marker 2). Test with a Python model on 400 random steps and a schema check (2/0).
- Uploader: over the budget it keeps the retry state in memory (`dueAt`) instead of rewriting the job file, skips the settled marker, pauses up to the waiting poll while the budget is full, and reports `backedOff`; removals that drain the spool are always done. Test: 20 jobs at a 507 cache with a budget of 10 events: exactly 3 job files rewritten, 17 backed off, 20 retried, none lost (uploader tests 21/0).
- Not done: other daemons (sidecars, replica scratch) declare no budget yet, they can adopt `createFileEventBudgetV1` and a `fileEvents` row; `repo doctor` already reports fseventsd resident memory with a warning at 2048 MB and the restart recommendation (`host.event-daemon-heavy`), but not the change rate of the tree: that needs a Rust probe and schema/rule rows and was not started (no reliable Rust build under the current load).
- Registry test `units compiled while the cache is unreachable ...` fails under load 100 (the sweep starts no worker: the uploader lock is still held, probably by a worker that started after the test killed workers); unrelated to the budget, not changed.

## cln-fsevents round 2 (registry cause, budgets, doctor rate)

- Registry test "units compiled while the cache is unreachable": cause was the test. The detached worker takes `uploader.lock` after the spawning call returned (load 120), `killWorker` found no holder and killed nothing; the late worker then held the claim and the sweep correctly skipped it (evidence: STARTALIVE 28 times, no spawn failure). `killWorker(cache, true)` waits for the holder. Dead holders were already replaced by `tryClaimV1`. Registry file 3/0.
- Sidecar file-event budgets: `sidecar/📉️file-events` (schema rows for every role and service of the priority schema, gate with a 10 s floor, Python-model test) on the ready beat thread, the graph-read runner record, the cache memory-facts file, and the replica state writes (`persist`, test in `💾️state/🧪️tests`). Forced persists always go through.
- Doctor change rate: the replica daemon publishes `changes` {eventsPerMinute, windowMilliseconds, events} in `replica-status.json` from its folded-event counter (`ChangeMeter`, Python-model test); the doctor probe `📈️change-rate` reads it when the record is fresh and walks the tree only when no replica runs. Rule `host.tree-change-rate-high` (en/de). Doctor schema restored to compact house formatting (diff is additions only).
- Note: the replica counter is `RefreshStats.folded_events` (events folded from every origin including the own one); the daemon did not expose it before, so the status record now carries it.
- Pending: cargo tests of the doctor crate, the CLI crate probe tests and the daemon crate meter test wait on the capacity ledger.
