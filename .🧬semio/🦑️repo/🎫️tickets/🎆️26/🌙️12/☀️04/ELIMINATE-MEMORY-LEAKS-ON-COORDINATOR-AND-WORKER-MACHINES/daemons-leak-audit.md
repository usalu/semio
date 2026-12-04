# 🔬️ Daemon Leak Audit: Sidecar Roles, Remote Execution, Warden, Boot Entry, Reaper (2026-12-04)

Scope: every long-running process on coordinator and worker machines except the sidecar `cache` role / `🌐️remote-cache/`, the replica supervisor and relay, and `repo service host` / `🚪️door/` (owned by other agents).

## 📏️ Measurement

Source: `🗑️generated/footprint.log` (phys_footprint every 30 s, 03:49–04:20 local), `ps` census at 04:20.

| Process | Age at census | phys_footprint trend (30 min window) | Verdict |
|---|---|---|---|
| sidecar launchers `agent` / `scheduler` / `cache` (15965/15966/15967) | 4 h 15 min | 16 → 16 MB, flat | bounded |
| `scheduler` child (42325, replaced by 12233) | 1 h 27 min | 88 → 91 MB | flat within noise |
| `agent` child (61634, now 97018) | restarts on every code edit (≈ 10–20 min on the coordinator) | 112 → 116 MB (max 141) | bounded in the window; leak below fixed |
| `graph` / `pool` / `spool` / `ready` children | 12–15 min | start-up ramp (88→106, 71→86, 37→39, 60→91 MB), then flat | bounded in the window |
| graph runner (75730, detached by design) | 23 min | 9 → 8 MB | bounded |
| host warden (52489, now 97610 after a handover) | 4 h 24 min | 77 → 81 MB before the survey (4 h), 77 → 79 MB (max 98) in the window | slow growth; root cause below, fixed |
| fleet boot entry `boot.mjs run` (923) | 9 d 2 h | 12 → 12 MB (max 13) | bounded, no fix needed |
| reapers (34179, 35303, 37966, 60280, 77613) | 20 min – 12 h 55 min | 10–11 MB each, flat | bounded |

Leftover / orphan census (04:20): every reaper's target is alive (5 reapers, 5 live targets, one per watched parent); no duplicate role (one launcher per role, one child per launcher, the `agent` supervises one `ready`; `graph`/`pool`/`spool` were being restarted by the code edits of this ticket); the only ppid-1 processes are the three launchers, the warden successor and the detached graph runner, all by design. The steady state of the coordinator is short: every edit of a role's closure restarts it (the agent restarted three times during the audit), so a slow per-turn leak shows in the long-lived processes (warden, launchers, scheduler, worker machines that see fewer edits) rather than in the window.

Runtime probes (`daemons/signal-listener-probe.ts`, Bun 1.3.14):

- An abort listener added per turn to one long-lived `AbortSignal` and never removed is retained with its closure: 20 000 listeners capturing 4 KiB each held 89 MB against 14 MB when removed.
- Each such listener also makes every later `addEventListener` on that signal scan the list: 77 µs per add after 20 000 turns against 0.7 µs; an add/remove pair costs 308 µs with 20 000 leaked listeners against 2 µs.
- `fetch` with `AbortSignal.any([live, AbortSignal.timeout(…)])` retains nothing (0 KiB per fetch over 20 000 fetches); `node:timers/promises` `setTimeout` with a signal removes its listener.

## 🧭️ Findings, Root Causes, Fixes

### 1. Abortable sleeps that leave their abort listener (agent, worker, load reporter, scheduler, spool, graph, pool, warden, topology address watch, offload clients)

Root cause: one primitive was hand-written about twenty times as `new Promise(done=>{const timer=setTimeout(done,ms);signal.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});})`. When the timer wins, the listener stays on the signal, which lives as long as the process or the role. Every loop turn therefore leaks one closure and slows every later add on that signal:

- warden main loop (`ports.sleep`, every 2–5 s for the life of the warden: ≈ 1 800 listeners per hour; matches its slow 77 → 81 MB growth),
- remote-execution worker loop: the admission-refused retry every 2 s and the slots-full wait,
- load reporter (every `loadIntervalSeconds`), agent worker retry (every 30 s),
- sidecar shared `sleep` used by the `scheduler` (every 60 s), `spool` (every sweep), `agent`, `graph` and the `cache` role,
- graph stall lease wait, owner pool default sleep (`pool` role: both the pool module and the separate copy in its runner `🌐️owner-pool/🏃️runner/🟨️.mjs`, which polls the wave pointer every turn), topology address watch and advertisement (in the `agent`), offload beyond-host / admission / checkout-test / client waits (build processes on long signals),
- second wave (build library, no other owner): `💓️renewal` (lease renewal loop), `🚧️limits/👁️watch`, `🏥️compile-health/🏃️round`, `💥️broken/🏃️sweep`, `🧺️fleet-collect/⌨️command`, `🌡️host-capacity/💽️disk` (watermark wait), `🔧️tools/🐙️semio/🌐️remote` (retry backoff).

Fix: one canonical primitive `sleepUnlessAborted(milliseconds, signal?, arm?)` in `🧰️framework/🔨️modules/⏳️async/🔔️event-wait/🟦️.ts` (exported by the package entry `📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts`): resolves by timer, abort or wake (`arm` hands out the wake, an infinite time waits for abort or wake only) and removes timer and listener on every path. Every leaky copy in scope was replaced by it (script `daemons/replace-leaky-sleeps.py`, fail-closed, plus four hand edits; second wave `daemons/replace-leaky-sleeps-wave2.py` and the owner-pool runner `daemons/replace-leaky-sleeps-wave3.py`, both fail-closed: every replaced text must occur exactly once and every import must resolve, else nothing is written); the sidecar's shared `sleep` delegates to it, so the `cache` role is fixed too without touching its file.

Tests: `🔔️event-wait/🧪️tests/🔣️.json` (language-agnostic rows: ended by timer/abort/wake, 500 sleeps on one live signal leave 0 listeners), `🧪️tests/🟦️.ts` (rows plus the system timer `node:timers/promises` as reference implementation for the timer/abort rows), `🧪️tests/🐍️.py` (asyncio oracle, same rows, same results). The rows fail on the old implementation (4 of 7 fail: listeners left 1 and 500).

### 2. Reaper: registrations of children that ended without `remove`

Measured: no reaper outlives its target and none accumulate (one per watched parent; each exits on pipe close). Code review: the sentinel's `pinned` map grows by one per child whose parent never sends `remove` (every current caller unregisters, but nothing bounded it), and a partial line without newline could grow the stdin buffer without bound.

Fix: `pruneReaperRegistrationsV1` drops the registrations whose pid no longer exists once the table reached `pruneEntries` (64) and twice the size left by the last pruning (amortised: one `kill(pid, 0)` per entry per doubling; Windows jobs of dropped pids are released); a partial line over `lineBytesMaximum` (4096) is dropped. Policy numbers in `🧬️schema/🔣️.json`.

Tests: `🧹️reaper/🧪️tests/🔣️.json` (rows incl. 10 000 forgotten children never holding more than 64), TS rows and the Python oracle `🧪️tests/🐍️.py`; the existing parent-death tests still pass (12 of 12).

### 3. Reviewed and bounded (no change)

- Scheduler (`🗓️scheduler/🟦️.ts`): finished operations are dropped after 60 s, wait samples capped at 512, durations at 32 per need class (closed set), cool-downs forgotten with their worker, load table keyed by origin with expiry; `reserved` and the refusal tallies are keyed by origin (bounded by the fleet).
- Worker: `running`/`demands`/`grants`/`resumable` cleaned in `finally`; outputs capped by `LIMIT`; `fetch` through `AbortSignal.any` retains nothing (probe).
- Launcher (`🛰️sidecar/🟦️.ts`): fixed intervals, child handles replaced, kill timers cleared on exit.
- Ready role: the module-level stage watch map deletes its entry when the run settles, observers remove their abort listener; per-stage maps are keyed by the fixed stage set; containment arrays are per run.
- Stall profiler: off unless `SEMIO_STALL_PROFILE=1` (already fixed earlier); loop-lag watch keeps counters only.
- Metrics collector: maps keyed by the catalogue ids and the ring files; rings are fixed-size files.
- Warden: verdict cache retained only for live command lines, swap/compressed histories trimmed to their window, flaps/claims/footprints pruned to live subjects, alarm/tick/cost windows capped.
- Boot entry: its `pause` and the child watch remove their listeners; 12 MB over 9 days.

## 🧪️ Test Runs

- `bun test 🔔️event-wait/🧪️tests/🟦️.ts`: 7 pass; Python oracle agrees on all rows.
- `bun test 🧹️reaper/🧪️tests/🟦️.ts`: 12 pass.
- Remote execution, worker and warden suites (`🌐️remote-execution/🧪️tests`, `👷️worker/🧪️tests`, `🛡️warden/🧪️tests`): 108 pass, 5 fail. None of the failures is in code this change touched: two worker codegen tests (the sandboxed rustc stub exits 128) and three warden decision/oracle tests (compressed-memory trigger expectations against the policy file, which another agent edits concurrently; the loop's sleep is not involved).
- Sidecar, offload, owner pool and topology suites (58 files, `daemons/run-touched-tests.sh`): 411 pass, 13 fail. Diagnosed: the owner-pool failures come from the remote-cache store (`🌐️remote-cache/💾️store`, another agent's area), the closure/derivation failures from concurrent edits (`SEMIO_CONCURRENT_EDIT` vanished files) and a script deadline, the code-record and mirror failures from store files that do not appear (no sleep involved). The scheduler/agent cluster test fails because the scratch checkout has no rustc (`no-toolchain`); its load reports arrive on every interval through the new sleep. The supervised-heartbeat test passes alone and only fails next to the cluster test (load).

- Second wave, each module's suite in the foreground: `💓️renewal` 11 pass, `🚧️limits/👁️watch` 9 pass, `🏥️compile-health` 9 pass, `💥️broken` 21 + 15 (`🔁️continuous`) pass, `🧺️fleet-collect` 28 + 5 (`dry-run-cancel`) pass, `🌡️host-capacity/💽️disk` 17 pass, `🔧️tools/🐙️semio` 40 pass; 0 fail. The port types of all seven accept `sleepUnlessAborted` unchanged (`(milliseconds,signal?)=>Promise<void>` or `(milliseconds)=>Promise<void>` through a closure).
- Owner-pool runner: `🌐️owner-pool/🧪️tests/🟦️.ts` 34 pass; `🧯️backoff`, `🔔️keep-alive`, `🌊️early-wave`, `🎛️one-budget`, `🔁️single-writer` 29 pass; 0 fail.

## 🔎️ Repo-Wide Sweep For The Leaky Pattern

Script `daemons/sweep-leaky-sleeps.py`: every `addEventListener("abort"` whose surrounding 800 characters start a timer but never call `removeEventListener` (tests, `node_modules`, `dist`, `target`, caches and tickets skipped): 82 hits over the whole repository. Triaged by hand: the hits that are not sleeps are one-shot cancellations of a child process, socket or request that end with the operation, whole-process shutdown hooks, or bundled third-party code in `📤️distribution/🧶️bundles` and `📤️dist`. The twelve sleeps it found were all swapped in a third wave (`daemons/replace-leaky-sleeps-wave4.py`, fail-closed like the others). Each keeps its old outcome on abort: the resolving ones delegate, the ones that rejected with the abort reason add `signal.throwIfAborted()`, and the ones with their own error keep it (`"aborted"`, `"space artifact creation: cancelled"`, `DOMException("Export cancelled","AbortError")`).

| Place | Before | Exposure | Tests (foreground) |
|---|---|---|---|
| `💻️os/…/🏪️store/👷️worker/📌️document-check-in` `waitForDocumentCheckIn` | resolves | one listener per poll on the document's signal in the long-lived backbone worker; highest | no test drives it; `📚️worker-law-suites` (vitest, `🧪️tests/🎚️config`) loads the worker: 100 pass |
| `💻️os/…/📇️space-artifact-creation` poll | own error | per poll, bounded by the operation | `📚️worker-law-suites` incl. the space-artifact-creation suite: 100 pass |
| `⚡️caching/…/🔌️nx/📦️graph:196` capacity poll | resolves | per poll while waiting for the graph slot | `⏱️deadline` 2 pass 4 fail, `🟦️.ts` 1 fail; all environmental: the tests refuse the live repository store of the checkout, and the main file resolves a module from a stale `~/.l/…/boot-LP1` directory; none reaches the capacity poll |
| `🏃️process/🔒️leases/🪟️windows` `sleep` port | abort reason | Windows lease retries | `🔁️replaced-file` 3 pass; `⏳️wait` 12 pass 3 fail (`queued-onWait-*`: "Lease wait failed to settle" in a child running Bun 1.4.2); this port runs only for `busyCodes`, which list `win32` only, so it never runs on this macOS host |
| `🚉️land/🪟️overlay` `landPauseV1` | own error | every caller's retry | `♻️overlay-update` 3 pass |
| `🧹️cache-gc/⌨️command` `sleep` port | abort reason | per gc run | 30 pass |
| `📐️conformance/🏃️runner` | resolves | per run | 15 pass |
| `🧰️tool-setup/📈️step-progress` `wait` | abort reason | retry backoff | 15 pass |
| `💾️cache/📂️descriptors` backoff | abort reason | bounded by the attempts | 2 + 2 pass |
| `🎓️teaching/…/🧍️staffage/…/🖼️raster` `wait` | own error | one listener per recorded frame (browser) | browser-only: the frame pacing runs under `MediaRecorder`, which no runnable test exercises (the export tests stub `rasterise`); the downloads suite (vitest) loads the module: 8 pass |
| `🧪️testing/🧮️matrix` | abort reason | test tooling | 19 pass |
| `💻️os/…/🧑‍💻dev/🧪️testing/🧭️journeys` | abort reason | test tooling | 15 pass |

The os store worker imports the primitive through the browser-safe facade `@semio-tech/framework/async` (one export line added there; `event-wait` imports nothing, so it is browser-safe). The store worker's `🔁️acyclic-import-graph` test fails on a cycle among twelve other worker modules (actor-lifecycle, folder, hub-outbox, hub-session, …) that includes neither edited file; it predates this change.

Re-read at the end of this ticket: `🔁️replica/🧱️consolidate`, `🥾️bootstrap`, `🛰️relay`, `🛟️supervisor`, `🗺️topology/🥾️provision` and `🌐️remote-cache/🧭️peers` already wait through `sleepUnlessAborted`; no leaky shape is left in them.

## 🪤️ `AbortSignal.any` In Long-Running Processes

The probe (`daemons/signal-listener-probe.ts`, Bun 1.3.14) showed two things. A composite that gets an abort listener and is created per turn from a long-lived signal stays alive even after it fires (80 MB for 20 000 × 4 KiB). A composite handed only to `fetch` retains nothing. Every `AbortSignal.timeout` in a composite also keeps its timer until it expires. Sweep of `AbortSignal.any(` outside tests in remote execution (server, worker, scheduler, sidecars, offload), the warden and host capacity, the unit-cache client, remote-cache and the replica: 48 sites.

**Primitives.** The unit-cache agent's `withDeadline(milliseconds, signal, work)` takes the composites that carry a timeout: `work` gets its own controller, aborted by the deadline or the outer signal through one listener, and timer and listener are removed when `work` settles. Composites without a timeout get a new sibling in `⏳️async/🔔️event-wait/🟦️.ts`, `followAbort(controller, signal)`. It makes a local controller follow a long-lived signal through one listener and answers the release, which runs in `finally`. It is exported from the package entry and tested under `🔔️event-wait/🧪️tests/🔗️follow/`:

- `🔣️.json`: five language-agnostic rows, including "a thousand released follows on one live source leave no listener".
- `🟦️.ts`: the rows, the platform `AbortSignal.any` as reference for the forwarding, and a 20 000-follow heap check.
- `🐍️.py`: a plain Python oracle that agrees on every row.
- Result: 7 pass. Before the implementation existed the suite failed (export missing).

**Replaced** (`daemons/replace-signal-composites.py`, fail-closed; all fifteen edited files type-check with the repo's own `tsconfig.json`, see `daemons/tsconfig-signal-composites.json`):

| Place | Before | Now | Tests (foreground) |
|---|---|---|---|
| `🛰️sidecar/🕸️graph/📥️adoption:46` per adoption turn | `any([signal, stop, timeout(turn)])` | `stop` follows `signal`, turn timer cleared in `finally` | adoption 5 pass |
| `📥️adoption:99` per status read | `any([signal, timeout(maximumWait)])` | local reader controller, follow and timer released when the read settles | adoption 5 pass |
| `📥️adoption:104` per eligibility check (every `watchMilliseconds`) | `any([signal, observation.signal])` plus its own listener | local controller following both, released in `finally` | adoption 5 pass |
| `📥️adoption:136` per adoption lease | `any([signal, control.signal])` | local controller following both, created after the lease and released with it | adoption 5 pass |
| `🛰️sidecar/🚦️ready:714` per sweep that wins the lease | `any([signal, leaseLost.signal])` | `leaseLost` follows `signal`; the release lives beside `renew` and runs in `leave()` | ready 59, `🪫️backoff-inodes` 6, `💽️disk-recovery` 12, `🔁️resume` 9, `🧮️early-admission` 6, process tree 16, plan producer 13, plan offer 7, mirror 2 pass; `🛑️external-stop` 1 fail in `readyRefreshV1` (refresh policy, unrelated) |
| `🖥️server:176` per ByteStream write | `any([call.signal, abandon.signal])` | `abandon` follows `call.signal`, released in `finally` | main suite cannot load (below) |
| `👷️worker:516` per scheduler call | `any([signal, timeout])` | `withDeadline` around call and body | main suite cannot load; `🧮️single-charge` 9, `🪑️stage-claim` 8, `🔥️cpu-headroom` 3, `🏋️unit-admission` 15 pass |
| `🌡️load:198` per report turn | `any([signal, timeout])` | `withDeadline` around post and body cancel | `daemons/reporter-listener-check.ts`: 2 000 turns, at most 1 listener in flight, 0 left |
| `🚀️offload:121`, `:188`, `:278` per offload | `any([signal, timeout])` | `withDeadline`; the two download tails run inside it | offload 43 pass, 1 fail (temp root inside the checkout finds a workspace root; environmental); command suite cannot load |
| `🛰️remote-operation/🔌️client:99`, `🔬️checkout-test/🔌️client:99` per download | `any([cancelled, timeout])` | `withDeadline` | remote-operation fleet-ranking 4, cas-recovery 3, cad-budget 6, lease-custody 6, command 1, native-source 3 pass; main suites cannot load |
| `🚦️admission:26`, `:99` per admission and status call | `any([probe.signal, signal])`, `any([signal, timeout])` | local controller following both; `withDeadline` | `🏋️unit-admission` 15 pass |
| `🎫️gate:717`, `:724` per grow and regrow | `any([control, ask])`, `any([control, abort])` | local controller following both; `abort` follows `control`; released in `finally` | process gate 35, upgrade/grow 9, own-pid-growth 7, upgrade/gate 11 pass |
| `🧹️disk-watermark/🎛️controller:41` per collector job | `any([controller, timeout(runMaximum)])` | `withDeadline` | 31 pass (with `SEMIO_TEST_PYTHON_BINARY`, the managed binding the suite requires) |
| `🧹️disk-recovery:114`, `:163` per collector, per consumer census | `any([signal, timeout])`, `any([signal, deadline])` | `withDeadline`; local controller following both, released in `finally` | 30 pass |
| `🌡️host-capacity/🟦️.ts:223`, `:319`, `:445` per growth request, nested reservation, capacity run | `any([ask, timeout])`, `any([signal, timeout])`, `any([base, signal])` | `withDeadline` (the growth block returns its refusal, the caller returns it); `withDeadline` (`reserveGraphPlanCapacityV1` already drops its own listener after the wait); local controller following both | host capacity 26, grow 1, nested 4, preempt-rerun 3, graph-plan 16 pass |

"Cannot load": every suite that imports `🔨️modules/🏃️process/🧪️testing/🗂️suites` dies before its first test. The runtime pin (`bunfig.toml` preload) re-executes tests under the pinned Bun 1.4.2, which resolves that import into `~/.l/3f08/boot-LP1/…`, a boot copy that no longer exists. The nx graph tests hit the same missing copy before this change. Affected here: remote execution (main and `🔎️why`), offload command, remote-operation main, checkout-test main and scheduler, native-source issuer.

**Kept, with reason:**
- `🗄️content:54`: `send` returns the `Response` and its callers stream the body afterwards. A `withDeadline` around the call would drop cancellation and the timeout from the download. The composite is fetch-only, and fetch-only composites retain nothing (probe).
- Once per process or role (bounded): sidecar `🗄️cache:65`, `👷️agent:32/88/90`, `🕸️graph:83`; `⌨️command:215/232` and `🚢️status:48/60` (one CLI invocation each); host-capacity `⌨️command:68`.

**Reported only** (owned by other agents):

| Place | Created | Owner |
|---|---|---|
| `🌐️remote-cache/💾️store:661` `writeSignal()` | every store write (`:678`, `:690`), timeout plus the store signal | cache agent |
| `🌐️remote-cache/💾️store:585` | every staleness judgement | cache agent |
| `🌐️remote-cache/⌨️command:170/188/359`, `🧭️peers:58`, `🧶️nx/🚦️single-flight:74/81` | per request, fetch-only | cache agent |
| `🔁️replica/🟦️.ts:1482` `lifetime` | every selected copy slot (one per file job), handed to `prepare` | replica agent |
| `🔁️replica/🚒️edit-health:130` | every edit-health check | replica agent |
| `🔁️replica/🟦️.ts:2615`, `:2828` | once per run (bounded) | replica agent |
| `🗃️unit-cache/📜️script.ts:313` | per compile slot wait | unit-cache agent (done by them, as the coordinator said) |

## 📌️ Left Open

- The `AbortSignal.any` sites reported above for the cache and replica agents.
- The suites that cannot load because the pinned runtime resolves `🗂️suites` into the missing `~/.l/3f08/boot-LP1` copy: rerun them through the canonical runner once the boot copy is rebuilt; the worker, server and offload tails are type-checked but not exercised by a test here.
- The combined run of the event-wait suites shows the deadline heap law (`⏰️deadline`, unit-cache agent) failing next to the other files and passing alone: heap noise across files.
- Pre-existing failures met while testing the third wave, none from this change: the store worker import cycle, the environment-bound nx graph tests, and the `queued-onWait` lease tests.
- A failed run of the sidecar restart test (`🧪️tests/🧮️closure`) left its agent launcher orphaned (ppid 1, temp root, 17 min; ended by this audit): a launcher started without `SEMIO_FLEET_SIDECAR_LEASE` has no end but SIGTERM. Production launchers carry the lease; the tests should always pass a short lease so a crashed test cannot leave one behind.
- The live processes run the old code until their next restart (not restarted by this audit); the trend should be re-read from `footprint.log` after a few hours on a worker machine.
