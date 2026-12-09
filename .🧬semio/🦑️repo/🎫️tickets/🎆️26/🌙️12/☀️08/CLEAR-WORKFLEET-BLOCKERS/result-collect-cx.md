# Lane CX: why six workers never answer `fleet collect --what=implementation`

Measured 07:19 to 07:40 CET on 2026-12-09, from the g1-server store `/Users/Shared/semio-store/v1/origins/<id>/`. Logs are under `🗑️generated/collect-cx/`.

## 1. Verdict per worker

A worker is down when both its readiness record and its replica attest have stopped. It is alive when the attest is fresh.

| Worker | ready.json age | attest.json age | Verdict |
|---|---|---|---|
| g1-m01 | 4.2 h (state ready, stage repo-mcp, refreshing) | 4.2 h | DOWN. All sidecar roles and the replica stopped together at about 03:26. `repo fleet status` says "no sign of life 3.9 h". Last pool beat 03:26, memory.json 03:26, head.json segment 99 at 03:26. |
| g1-m04 (Linux) | 11.1 h | 10.9 h | DOWN. Everything stopped at about 20:43 (Dec 8). Its last pool and attest entries are from 20:43. |
| g1-m13 | 83.9 h | 83.9 h | DOWN for 3.5 days. All writes stopped on Dec 5 19:42. Its roles are still recorded as "started 83.8 h ago" and its replica cursor is frozen (g1-server segment 298 against 312 now). Its old collect requests from Dec 3-4 never got a result. |
| g1-m19 | 10.7 h | 10.7 h | DOWN. Everything stopped at about 20:52 (Dec 8). Fault line: `could not compile semio-framework-repo-cli`. |
| g1-m02 | 9.0 h | 0.0 h (replica live: seg 92, cursors equal to the server's) | ALIVE, but its readiness supervisor is wedged. See 2b. |
| g1-m18 | 0.0 h | 0.0 h | ALIVE and serving. Its ready role restarted at 07:04:48 on current code. See 2a. |

`repo fleet status` agrees: m01, m04, m13 and m19 are "offline"; m02 is "lives but its warden is not visible, last record 8.7 h"; m18 is "working".

## 2. Alive workers

### 2a. m18: a one-shot `handled` mark lost the request

m18 collected at 06:33 in 10 s. The 07:02 request (`d78f0390b7c4`) got no `picked-up` result and no pickup-owner record, although the new ready process (pid 40696, started 07:04:48) ran for 12 of the request's 15 minutes.

Root cause, in `🧺️fleet-collect/🟦️.ts`, function `handle`:

- It did `state.handled.add(key)` before it decided anything.
- Every transient outcome then returned `false` and was never looked at again by that process:
  - `signing.verify` returned `undefined`, meaning the store does not yet register the requester. The first tick of a fresh role does a cold registry read and a bounded `learn`, so on a loaded or slow machine it can time out.
  - The role is draining for a restart.
  - The record is not fully replicated or is unparsable.
- Nothing retried within the process, because the retry happens only on process restart.
- The worker answers only after its ready role restarts. The role is restarted often on promotion, but it is also restarted never when it is wedged.
- The existing tests used a fresh `createFleetCollectWorkerStateV1()` for the second pickup, which hid it.

Proof that m18 itself is healthy: a probe request at 07:20 (`825daaf8e746`) was picked up and answered in 8 s ("implementation freed, 0 B").

### 2b. m02: the readiness supervisor is wedged on old code

- `ready.json` was last written at 22:35 on Dec 8. `memory.json`, `pool.json`, `sidecar-code.json`, `partitions.json` and `addresses.json` all stopped at about 22:36.
- The replica daemon and the compile-health and converge writers are fresh up to 07:18.
- Its sidecar roles run old code: `ready`, `graph`, `pool` and `agent` are all `current:false`, 8.8 h old. `beatMilliseconds` is 120000, the old value; the current code uses 30000.
- The collect pickup lives in the ready role's own timer (`🚦️ready/🟦️.ts`, `collect.tick()`). That timer is the same one that publishes memory.json and sidecar-code.json, so a dead timer means no pickup. The silence matches `ready-wedge.json` ("store writes wedged").
- m02 therefore cannot adopt today's fixes, including the one in 3, until its role is restarted. That needs a hands-on restart, or a later restart window that has not come. I cannot reach m02 to restart it.
- Its `fault` is a pasted `repo --help` usage text (a stage mis-invocation from old code), not a crash.
- The `repo fleet collect` requests sent at 07:20 and 07:29 to m02 are still unanswered. Result: no pickup.

## 3. Fix

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🟦️.ts`:

- `handle` is split into `decide` and a thin `handle`.
- `decide` returns a `LATER` marker for undecidable cases: unparsable or invalid envelope, `verify` returned `undefined`, or role draining.
- `handle` adds the key to `state.handled` only for a decision.
- A `LATER` request is retried on every pickup of the same process. It is given up after one request lifetime (`P.expiryMilliseconds`, 15 min, from the first look), so stale garbage is not re-read forever.
- State gained `waiting:Map<string,number>`.
- No schema change was needed.

Tests added in `🧪️tests/🟦️.ts`, using the same state across pickups:

- One process looks again at a request it could not decide yet. Covered: unregistered requester, restart drain, half-written record. They are retried until the request expires.
- A permanently undecidable request is given up after one request lifetime.
- Result: 3 passed (the two new ones plus the existing restart test). The full file runs 31 pass, 9 fail. The 9 failures are the disk-image tests timing out on g1-server's wedged `storagekitd` ("the overlay volume is unavailable"), not code failures. Log: `test1.txt`.

Promotion: `SEMIO_REPO_SEAL=promote repo capacity run --memory=3072 -- repo fleet status` exited 0 and sealed snapshot a2bf3e656a67 (`promote.txt`).

## 4. Re-collect of the six (no SEAL variable, `--wait=420`)

Requests were 08be7f0d2929 (m01), 94de01166ac8 (m02), 598b386729f0 (m04), 0ca1a6d0daa9 (m13), ca48dd0f5445 (m18) and a0ef819a008d (m19). Log: `collect-six.txt`.

| Worker | Result |
|---|---|
| g1-m18 | Answered. Picked up, ran, "implementation freed, 0 B", done in 145 s on the promoted code. |
| g1-m02 | No answer (its role is wedged on pre-fix code). |
| g1-m01, m04, m13, m19 | No answer (down). |

Since m18 was the only one of six that could answer, the "keeps expiring on the same six" picture is explained: four are down and one is wedged. m18's miss was the `handled` bug, now fixed and answering. The requests stay valid for 15 minutes; m02 may still answer if its role restarts in that window: `repo fleet collect status <id>`.

## 5. User actions for the workers that are truly down

Evidence is that both the sidecar and the replica daemon are silent, so the whole machine is off, asleep, hung or logged out. "No sign of life" is what `repo fleet status` also shows.

- **g1-m13**: silent 3.5 days since Dec 5 19:42. Probably powered off, asleep or off the network. Check power, network and login. After boot, ensure the replica daemon starts and bootstrap it if the cursor stays at segment 298 (`result-worker-v.md` Part 3/4). Its old ready role (pid 85005, started 83.8 h ago) is on old code.
- **g1-m04** (Linux, `ueli-workstation-lin-1`): silent for 11 h and does not answer ping. Check the box physically (desktop session pressure and swap 8 GB were reported earlier: kernel hang or OOM freeze is likely).
- **g1-m19** (`Uelis-Mac-mini`): silent for 10.7 h. Likely a crash or kernel panic under load (the watchdog panic memory entry applies). The hostname is shared with other minis, so ping is inconclusive. It also carries a repo-cli compile error (`could not compile semio-framework-repo-cli`) that needs a fresh bootstrap or install once it is back.
- **g1-m01** (`Uelis-Mac-Mini-5`): silent for 4.2 h since about 03:26. Check the machine; it has a shared hostname too.
- **g1-m02** (alive, wedged ready role): the sidecar roles on m02 need a restart, because the pickup cannot run until its ready role is restarted on current code. For example, on the machine: restart the sidecar launcher, or log out and in, or reboot.
- Reminder, not new: g1-server needs `sudo killall storagekitd`, which blocks the disk-image tests and any attach.

After any of them returns, `repo fleet collect g1-mNN --what=implementation --wait=420` collects them. It takes about 2.5 min on m18; the fix means that a request that meets a restarting or cold role is no longer lost for the process lifetime.

---

# Appendix (coordinator request): the replica daemon ends and restarts a stalled role

## What owns the ready role

- The ready role is one of the sidecar children of the replica daemon: `🔁️replica/🧷️sidecars/🟦️.ts` (`createSidecarsV1`), wired in `🔁️replica/🟦️.ts` (line 2901).
- The "supervisor" in `🔁️replica/🛟️supervisor` supervises the replica daemon itself (boot limits, loop-block restarts); it does not own roles.
- On macOS, Linux and Windows alike, a role is a plain detached child process of the daemon (`spawn(process.execPath, [entry, ...])`, `detached:true`, own log `.cache/f/sidecars/<name>.log`). There is no launchd unit per role.
- A daemon that restarts adopts a live role whose entry script hash is unchanged, through a record file (`<name>.json`, written every 2 s) and a lease.
- The pre-existing rules did not look at the role's own heartbeat. Only the record's `wallMs` was checked, and that record is written by the launcher thread even when the role's work loop is wedged. That is exactly m02's state, and why it was never restarted.

## Change (schema-first, TypeScript implementation)

- `🧷️sidecars/🧬️schema/🔣️.json`:
  - `Protocol` gains `staleMilliseconds: 900000` (15 min) and `heartbeatCheckMilliseconds: 30000`.
  - New `Heartbeats` const: `ready` is `[memory.json atMs, ready.json updatedMs]` below `<store>/v1/origins/<origin>/`. Both are refreshed within seconds on every healthy worker.
- `🧷️sidecars/🟦️.ts`:
  - New `sidecarHeartbeatAgeV1(store, origin, name, now)` returns the age of the freshest readable declared record, or `undefined`.
  - In `tick`, a running child (own or adopted) older than the bound whose freshest heartbeat is at least the bound old is ended via the normal `end` path (SIGTERM, then SIGKILL after the grace). A typed note is kept in `lastExit` and shown in `health.json`: `heartbeat-stale <file> <n> s old, bound <n> s (<exit/signal>)`.
  - A store that does not answer, or no readable record, gives no verdict, so the role is never ended for a store problem.
  - Back-off and rate bound: the normal restart back-off applies. A restarted role must also run for the bound (15 min) before it can be judged stale again, so a role that stays stale is restarted at most once per 15 min.
- Not done: the Rust twin `🧷️sidecars/🚀️slots/🦀️.rs` (the Rust daemon is not the one running on the workers; the TypeScript daemon is). Only the schema is shared with Rust; the same rule is not yet ported there. This is a known parity gap.
- Tests in `🧷️sidecars/🧪️tests/🟦️.ts`:
  - The heartbeat is the freshest declared record, and an independent python computation agrees.
  - A fake stalled `ready` child (both heartbeats an hour old) is ended and restarted, with the typed note.
  - A child with a fresh heartbeat, one with no records, and a young one are left alone.
  - Result: 2 pass. In the full file, 14 pass and 3 pre-existing timing tests failed at the default 5 s timeout while the host was loaded. All 3 pass in isolation with `--timeout 60000`. Log: `sidecar-test.txt`.
- Promoted with `SEMIO_REPO_SEAL=promote repo capacity run --memory=3072 -- repo fleet status` at 07:44 (exit 0, `promote2.txt`).

## Does the daemon pick up supervisor code changes without a manual restart?

Partly. The mechanism exists: the daemon adopts sealed code snapshots from the store at its own restart window (`converge: code-adopting`, `newer-code`). The sidecar module is part of the daemon's code closure (`🟦️.ts` imports it), so a new seal carries it.

Observed on m02 after promotion at 07:44:
- Its daemon's attest `code` changed from `fa7b6de4` to `9aa5f716` at about 07:47, so it did adopt new code unattended.
- It then stayed on `9aa5f716` while the server moved on to `ad71762c`, and by 08:13 it was still there. The daemon adopts one seal per restart window, and the code keeps changing as peers edit.
- Therefore I could NOT confirm that m02's daemon runs a build with the heartbeat rule.
- `ready.json` on m02 was still 34693 s (9.6 h) old at 08:13, i.e. the ready role had not been restarted during the 30 min watch.
- Watch log: `🗑️generated/collect-cx/watch-m02.txt` (to 07:47) plus manual polls.

## Open: what to do if m02 does not heal

- The daemon adopts only at its restart window and one seal at a time. To force it, restart m02's replica daemon (or the machine): the new daemon boots on the freshest sealed code and the heartbeat rule ends the wedged ready role on its first 30 s check, since both heartbeats are about 9.6 h old and the role is older than 15 min.
- Alternatively stop the code churn briefly so that a seal lasts long enough for the daemon to settle on it.
- m02 has not answered the collect requests (`94de01166ac8`, `974efb60447a` and the earlier ones). Once its ready role restarts it will, with the collect fix.
- The rule heals any other worker with the same signature once it runs the new daemon code.

---

# Appendix 2: Rust twin and the 60 min m02 watch (08:14 to 09:14)

## 1. Rust twin `🧷️sidecars/🚀️slots/🦀️.rs`: NOT done, deliberately

`~/.local/share/semio/repo/current.json` still named generation `5fb192595dc2` after the whole 60 min until-loop (08:14 to 09:14), so g1-server could not compile and I wrote no Rust. Nothing uncompiled is in the tree.

Plan, ready to apply once the install finishes:
- **`Timing`:** gains `stale` and `heartbeat_check`, read from `protocol("staleMilliseconds")` and `protocol("heartbeatCheckMilliseconds")`. The schema already carries both keys.
- **`Slot`:** gains `checked_ms`, `note` and `ending_ms`.
- **Heartbeat helper:** a `heartbeat_age(store, origin, name, now) -> Option<(u64, String)>` in `🧷️sidecars/🦀️.rs` reading the schema `Heartbeats` const (min age over readable records; `None` means no verdict).
- **Running branch of `tick_at`:** after `renew`, if there is no note, `heartbeat_check` has passed, the slot is at least `stale` old and the age is at least `stale`, then set `note = "heartbeat-stale <file> <n> s old, bound <n> s"` and `signal_slot(index, false)`.
- **Escalation:** after the grace, `signal_slot(index, true)`.
- **`settle`:** formats `last_exit` as `"<note> (<why>)"` and clears the note, so the normal back-off restarts the role.
- **Tests:** in `🧪️tests/🦀️.rs`, one with a fake `sh` child plus stale and fresh heartbeat files, in the style of the existing peers test.
- **Checks to run:** `check -p semio-framework-replica-sidecars --tests` and its tests.

Parity gap stays open until then.

## 2. m02 watch (every 10 min, 08:14 to 09:14; `watch2.txt`)

| Time | ready.json age | ready pid | m02 code seal |
|---|---|---|---|
| 08:14 | 34730 s | 87965 | 9aa5f716 (no heartbeat rule) |
| 08:24 | 35330 s | 87965 | 39562215 (rule present) |
| 08:34 | 35930 s | 87965 | 39562215 |
| 08:44 | 36530 s | 87965 | 39562215 |
| 08:54 | 37131 s | 87965 | 937a12df (rule present, equals the server's seal) |
| 09:04 | 37731 s | 87965 | 937a12df |
| 09:14 | 38331 s | 87965 | 937a12df |

I checked in the store snapshots (`bootstrap/code/<hash>/files/.../🧷️sidecars/🟦️.ts`): 9aa5f716 lacks the helper, while 39562215 and 937a12df contain it.

Result:
- **Seal adoption:** yes. m02's attested seal contained the heartbeat rule from 08:24 and matched the server's current seal from 08:54.
- **Restart:** no. After 50 min with the rule sealed and 20 min with the current seal, the ready role (pid 87965) was still not restarted and `ready.json` was still not rewritten.
- **Likely cause (unproven):** the attested `code` is the adopted or staged seal, while the running daemon process loads it only at its own restart (window or boot). That fits `converge`'s "adopts at its next restart window". The sidecar supervisor then runs only inside a freshly started daemon.
- **Next step:** restart m02's replica daemon (or the machine). It boots on the current seal and the rule should end the wedged ready role on its first 30 s check. I cannot reach m02, so this is a user action. If the role is still not restarted afterwards, the rule itself is at fault and should be looked at.

---

# Appendix 3: daemon hand-off to adopted code (coordinator request)

## Finding: the re-exec path already exists; no second one was written

Grep of `🔁️replica` shows the restart-for-new-code path:
- **Where:** `🩺️attest/🟦️.ts`, `createAttesterV1`, wired in `🔁️replica/🟦️.ts` at about line 2874.
- **Behaviour:**
  - `start` records the digest of the code that runs, which becomes `code` of every attest.
  - `tick` watches the code on disk and answers `restart` when the digest differs from the running one.
  - The answer waits for a stable quiet period (`stableMilliseconds`), has a per-origin jitter (60 s span), and needs a minimum uptime of 30 s (300 s when returning to the code it started with).
  - It is deferred while `busy()` (apply queue or in-flight apply) for up to `busyCapMilliseconds` (300 s).
  - The daemon then runs `closeReplicaV1(checkpoint:true)`, releases the sidecars (the roles are adopted by the next daemon), emits `{"event":"restarting"}` and exits 0.
  - The boot supervisor (`🛟️supervisor`, `child()`) records a reload receipt and relaunches from the freshest code.
- **Safety nets:** refusal and self-check history (`refused.json`, `recordRefusedV1`), the `fallback` to the previous sealed snapshot (`inProcess` / `snapshotsOf` / `intact`), and the `🆕️newer-code` recovery.
- **Bounds:** all schema-declared in `🛟️supervisor/🧬️schema/🔣️.json` (`stableMilliseconds`, `jitterSpanMilliseconds`, `minimumUptimeMilliseconds`, `returnMilliseconds`, `busyCapMilliseconds`).

That is the hand-off requested (drain/checkpoint, defer while an apply is in flight, bounded, typed refusal note, fallback to the previous seal).

## The premise "a daemon adopts a seal but keeps running old code" did not hold for m02

- Attest `code` is the running digest. m02's changed unattended: `9aa5f716`, then `39562215`, then `937a12df` (the server's seal at 08:54), then `3309a8a5` (the server's seal, about 10 min after my 09:20 promotion). It follows the fleet seal within minutes.
- So m02's daemon runs current code, including the heartbeat rule from Appendix 1.

## Real gap found and fixed instead: a wedged role whose process still lives

In `claim` (`🧷️sidecars/🟦️.ts`), a record older than 15 s was treated as "free" and a replacement role was started while the old, still-alive but wedged process kept running. A start next to a live wedged predecessor is a plausible reason for m02: its `ready.json` never changes, and the new role could be blocked behind the old one (not proven; I cannot read m02's `sidecars/ready.log`).

The fix is in the TypeScript supervisor:
- A record whose process lives and that was silent for at least `Protocol.staleMilliseconds` (the same 15 min bound) is now retired with the existing SIGTERM, then SIGKILL after the grace path. The slot returns `waiting` until the process is gone and only then is the role started.
- `lastExit` carries the typed note `heartbeat-stale record <n> s old, bound <n> s (process <pid> alive, ended before the restart)`.
- Silent for less than the bound keeps the old behaviour ("free", replaced).
- Tests, all in `🧷️sidecars/🧪️tests/🟦️.ts`:
  - A real wedged `sleep` process with a record silent for 120 s against a 60 s bound is ended before the replacement starts, with the note.
  - A record silent for 20 s is not ended.
  - The earlier heartbeat test was stabilised: the freshest file can legitimately be `ready.json` or `memory.json`.
  - The full sidecars test file is green three times in a row: 18 pass, 0 fail with `--timeout 60000`.
- Promoted at 09:20 (exit 0, `promote3.txt`).

## m02 after promotion (09:20 to 09:33)

- The daemon adopted `3309a8a5` and its ready role (pid 87965) is still not restarted; `ready.json` is 39493 s old at 09:33.
- I therefore cannot claim m02 is healed. Two causes are still open and not distinguishable from here:
  - **(a)** The wedged role's record may be fresh enough for `claim` to adopt it, and its heartbeat files may not be older than the bound as measured by the daemon. They are: `memory.json` is from Dec 8 22:36 and `ready.json` from 22:35.
  - **(b)** The daemon's sidecar tick may not run on m02: it is gated on `attesterReady`, `sidecarsAdmitted`, not `parked` and `guard.state()==="ok"` (`🔁️replica/🟦️.ts` line 2974).
- m02's attest shows `loop-blocked-in-idle` x46 and `view.stale: true`, so (b) is plausible.
- **Needed from the machine:** `<worktree>/.cache/f/health.json` (the `sidecars` rows with the typed `lastExit` note) and `.cache/f/sidecars/ready.log` on m02. The note will show whether the rule fired.

## Rust twin

Not ported: `~/.local/share/semio/repo/current.json` still names `5fb192595dc2` after my last check (09:20), so g1-server cannot compile Rust yet. The same two rules (heartbeat stale and stale-record retirement) are pending in `🚀️slots/🦀️.rs`; the plan is in Appendix 2.

## Appendix 4 - Sidecar health is remotely observable (10:15, 2026-12-09)

Change (schema-first, `🔁️replica/🧷️sidecars/🧬️schema/🔣️.json` definition `Health`, Protocol `healthPublishMilliseconds`):
the daemon publishes `<store>/v1/origins/<id>/sidecars.json` every 30 s through `replaceOriginFileV1`, the writer of `attest.json`. Fields: write time, last supervisor tick, tick count, the gate (healthy, attesterReady, admitted, parked, store) and, per role, state, pid, start, launcher-record age, lastExit, restarts. Test: new test in `🧷️sidecars/🧪️tests/🟦️.ts`, validated against the schema with ajv. Sidecar tests: 21 pass.

Observation (m02, first record after promotion, 10:11):
- `ticks: 0`, `tickMs: null`, `gate.attesterReady: false`. The supervisor loop has never ticked on m02, so no role is supervised. That is why pid 87965 (ready, 11.6 h old, `current:false`) is never ended: the heartbeat rule never runs.
- Cause: the daemon ticks sidecars only after `attester.start()` resolves; `start()` awaits the code-digest probe and the first git observation. On m02 that never finishes (with `loop-blocked-in-idle` x46 in its attest). Other machines (m07, m10, m12, m14, m15) tick normally.

Fix (promoted as promote6): `sidecarGateOpenV1` opens the gate when the attester is ready or after `Protocol.bootGraceMilliseconds` (120 s) since daemon start; the tick moved ahead of the `running()===""` early return in `attest()`. Also: declared heartbeat files are now keyed by the topology child (`build-agent`, not the role names), and a running child whose own launcher record is older than the stale bound is ended (note `heartbeat-stale record ...`). Test for the gate and for the silent-record rule added.

Open: why the attester boot hangs on m02 (probe vs git observation) is not visible yet; extend `Health` with attester boot state if it persists. Rust twin still unported (current.json unchanged).

## Appendix 5 - m02 healed (coordinator confirmation, 2026-12-09)
After promote6, m02's `sidecars.json` shows ticks 779 and a fully healthy gate; its `ready.json` is fresh (running repo-mcp, attempt 48). The boot-grace gate plus the heartbeat rule restarted the wedged ready role remotely, with no user action on m02.

## Appendix 6 - m08 and m18 (10:40, 2026-12-09)

**m08** (`ready-log-repo-mcp-failed.txt`, 09:02; `sidecars.json` healthy, build-agent and compile-health running).
- The "Internal error: Original Script process terminated (557d4d71)" is a cancellation, not a fault: the adopted stage was stopped (`cancel`, SIGTERM from `repository:command`/`build:neutral-child`) and one script process, with no recorded sender, aborted with a plain `Error`, which the CLI boundary rendered as an internal error.
- Fix: new typed `ScriptProcessTerminatedV1` (`🛑️interruption`), thrown by the script process on an unattributed SIGTERM/SIGHUP and handled in `reportBoundaryErrorV1` as a silent exit 143/129. Test added (progress tests: 24 pass).
- The real current blocker on m08 is disk: `ready.json` says `disk-consumers`, stage repo-mcp needs 3490 MB free in `.cache`, 1761 MB free, automatic collection frees 0 B (no measured consumers). User action: free at least 1.7 GB on that volume (the volume holds 2206 of 233752 MB free).

**m18** (`ready-log-repo-mcp-failed.txt`, 09:43).
- "Build scheduler compilation failed (1)" was for crate `semio-build-scheduler`, not `semio-framework-repo-cli-replica-verbs`: it is not IN's oversized crate. The log has no rustc error at all, only `Compiling semio-build-scheduler`, then exit 1. The launcher turned a signal-killed cargo into `code ?? 1`, hiding the cause. The 25 changed files (first `Cargo.lock`) only mean the live tree moved during the 315 s snapshot copy; the result describes the snapshot.
- Fix (`🏗️native-build/🎟️admission/🟦️.ts`): the status now names the signal and whether this build sent it (`signal SIGKILL (not sent by this build)` or `(sent by this build after deadline|abort)`), so the next failure shows its root cause. Not yet proven which; m18 now reports `memory-low` (6733 MB available, 7667 MB floor, previous peak 4742 MB), so an OOM or lease-deadline kill is the likely source.
- Typecheck of that file: my changes are clean; the only error is in a peer's test (`🧪️tests/🚛️beyond-host/🟦️.ts`).

Promote (promote7) exit 0. Collect (collect-seven.txt): m08 and m18 now answer (freed 0 B). Expired: m01, m04, m13, m19 (down, user actions above). m17 refused: its worker does not know the class `implementation` (old worker code, not following seals) - needs a look.

## Appendix 7 - Rust twin at parity, agent-beat and the signal-text test (2026-12-09)

`repo cargo` works again (generation d32a3d233e47; invocation `repo cargo --store=shared --configuration=prototype -- <subcommand>`).

**Shared rules, one source.** The pure decisions now live in both languages and are exercised by the same language-agnostic vectors in `🔁️replica/🧷️sidecars/🧪️tests/🧫️fixtures/🔣️.json` (schema `Case` kinds `backoff|wanted|stale|claim|gate`; 52 -> 72 cases), and by an independent python oracle (`🧪️tests/🐍️oracle/🐍️.py`, run from the TS test):
- `stale` - `sidecarStaleNoteV1` / `stale_note`: `heartbeat-stale <file> <n> s old, bound <n> s`, in the order own launcher record, own process beat, freshest declared record; a child younger than the bound is never judged; a beat of another process proves nothing; a fresh beat never vetoes a stale record.
- `claim` - `sidecarClaimVerdictV1` / `claim_verdict`: free | adopted | retire | retire-stale.
- `gate` - `sidecarGateOpenV1` / `gate_open`: boot-grace gate (attester ready, or `Protocol.bootGraceMilliseconds` since daemon start).

**Lane DF's `agent-beat.json`.** New schema definition `Beats` (`build-agent` -> `agent-beat.json` below the machine path `.cache/f/ready`, fields pid / atMs / loopAgeMs, as DF's `agentBeatName`). TS `readSidecarBeatV1` (via `machinePathV1`) and Rust `read_beat` (via the machine-state crate, new dependency of the sidecars crate) read it; the beat counts as proof of a hung child only when it belongs to the child's own pid and its loop age grown by the time since the write reaches the stale bound.

**Rust supervisor (`🚀️slots/🦀️.rs`).** `Timing` gained `stale` and `heartbeat_check`; the running branch of `tick_at` runs the heartbeat check (every 30 s, after the bound of uptime), notes the reason, ends the child with SIGTERM and kills it after the grace; `settle` formats `lastExit` as `<note> (<why>)`; `claim` uses `claim_verdict` and notes a stale record of a living process. Not ported: the `sidecars.json` publication (`Health`) and the daemon-side gate call in the Rust daemon (`🏃️daemon/🛟️supervise`), whose loop is a separate piece; `gate_open` is ready for it.

**Tests.** TS sidecars: 22 pass. Rust `check -p semio-framework-replica-sidecars --tests` clean; `test -p semio-framework-replica-sidecars`: 8 passed, including the fixture test over all kinds and a real-process test where a `build-agent` child with a stale beat of its own pid is ended with a typed note and restarted, while a stale beat of another pid does nothing.

**Signal-text test (m18).** `cargoEndStatusV1` extracted from the scheduler build and tested over real processes (`🎟️admission/🧪️tests/🛑️cargo-end/🟦️.ts`): `exit 1` -> `1`, `kill -9` -> `signal SIGKILL (not sent by this build)`, `kill -15` with a deadline/abort cause -> `signal SIGTERM (sent by this build after deadline|abort)`. 1 pass.

## Appendix 8 - Rust daemon side, promote and collect (2026-12-09, afternoon)

**Promote** (promote9): exit 0, sealed snapshot 1b89397f7aa6. **Collect** `--all --what=implementation` (collect-eight.txt): every worker answered, none expired (m01, m04, m13, m19 no longer in the run); m06 and m17 refused with "implementation is not a class this worker collects; the closed set is unit-cache, content-store, ticket-output, overlays, leaked-images" - their daemon runs old code and does not follow the seals (user action: restart their replica daemon). Many workers report `replica applies none of 0 queued events` with thousands of `error`/`loop-blocked-*` failures (m02, m05, m10, m11, m16, m18 and others): their live tree is behind, so a promotion finds nothing new; that is a fleet-wide replica fault for its own ticket, not a collect problem.

**Rust daemon (`🏃️daemon`).** Parity with the TS daemon:
- `Sidecars::health(gate, now)` (`🧷️sidecars/🚀️slots/🦀️.rs`) builds the `Health` record (tick time, tick count, gate, per role pid / start / launcher-record age / lastExit / restarts); `check_health` validates it against the closed schema.
- `Supervision::tick` (`🛟️supervise/🦀️.rs`) ticks the sidecars only when `gate_open(attester_ready, boot, now, bootGraceMilliseconds)`; the daemon loop calls `supervision.attester_ready()` once `Fleet::booted()` (the first view of the store is filled). A hung attester boot therefore never leaves the roles unsupervised beyond 120 s.
- `publish_health` publishes `origins/<origin>/sidecars.json` every `healthPublishMilliseconds` through `replace_origin_file`, the store path of attest, on its own thread so a stalled store never blocks a round.
- Tests (`🛟️supervise/🧪️tests/🦀️.rs`): the record is published at once with zero ticks and `attesterReady:false`, then shows ticks once the attester is ready; a supervision opened 200 s ago runs its sidecars without the attester.

**Cargo.** The shared build image had 3.5 GiB free (host 84 GiB, so the coordinator's figure was the host volume, not the image); `repo cache gc --reclaim=8GiB` freed nothing because seven live compilers held their lanes, and `--store=isolated` shares the same gate. Peers freed the image later (13.8 GiB free); my run then queued on the capacity ledger (load 32-47, 12 running, 10 waiting).

## Appendix 9 - E0308 fix, replica freeze acknowledgement (2026-12-09)

- **E0308 at `🧷️sidecars/🦀️.rs:174`** (my `check_health`: `validate_json` returns `Result<ValidationProgress,_>`, the signature wanted `Result<(),_>`): fixed at 15:14 with `.map(|_| ())`. The run that followed (rust-test6) compiled `semio-framework-replica-sidecars` and `semio-framework-replica-daemon` and executed their tests, so the fix compiles; the daemon supervise test `a_hung_attester_boot_never_leaves_the_sidecars_unsupervised_after_the_boot_grace` and 18 other supervise/update/epoch tests passed. The run never printed a final `test result` line (the long daemon convergence tests ran over 60 s under load 30+).
- **One test failure of mine, fixed in code, not yet re-run:** `the_sidecars_wait_for_the_attester_or_the_boot_grace_and_the_daemon_publishes_their_health_record` failed because it waited for a second record that the 30 s publish interval would not produce within its 10 s window. The supervision `Timing` gained a `health` interval (default: the schema's `healthPublishMilliseconds`; tests use 100 ms) in `🏃️daemon/🛟️supervise/🦀️.rs` and its test config. Landed before the freeze; compile-atomic (both edits are in one file pair and use only existing items).
- **Unconfirmed:** `check -p semio-framework-repo-cli` (and a re-run of the daemon tests) is refused by the cargo disk gate right now: the shared build image has 1.2 GiB free of its 8 GiB threshold (peer builds refill it as fast as `repo cache gc` frees it). I could not run it; I will not edit anything again to chase it.
- **FREEZE:** acknowledged. I made my last edit under `🤝️shared-worktree/` before this message and will only read and run tests until "FREEZE END". I did not see "FREEZE START" in a coordination file yet.

## Appendix 10 - Rust tests under the freeze (2026-12-09, 16:25; no edits made)

Command: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-framework-replica-sidecars -p semio-framework-replica-daemon` (log `🗑️generated/collect-cx/rust-test7.txt`; queued on the capacity ledger for about 15 min at load 60+, then compiled).
- **Daemon crate, so far 18 tests ok, 0 failed:** all 8 `supervise::tests::*`, including the two new ones (`the_sidecars_wait_for_the_attester_or_the_boot_grace_and_the_daemon_publishes_their_health_record`, which failed in the previous run and now passes with the 100 ms health interval, and `a_hung_attester_boot_never_leaves_the_sidecars_unsupervised_after_the_boot_grace`), 4 `update::tests::*`, and the `epoch`/`selfcheck` tests. The long convergence tests (`tests::two_daemons_converge_...`, `stage_tests::...`, `tier_tests::...`, mass-delete, restart, tree-epoch) are still running after 40+ s each under the host load, so the run has printed no final `test result` line yet; they do not touch sidecars.
- **Sidecars crate:** the sidecars binary runs after the daemon binary in the same invocation and has not been reached. A separate `test -p semio-framework-replica-sidecars` was refused at 16:23 because lane IN's reinstall of `repo` is running ("The installed repo does not match the checkout's contract"). Its last complete run (8 of 8, before the freeze) passed; the Rust sidecars source is unchanged since. A re-run is pending until the reinstall finishes.
- `check -p semio-framework-repo-cli` is lane IN's, not repeated here.

## Appendix 11: build-agent restart hang (fleet-wide, 15:34 UTC)

Evidence: on m02/m07/m10/m12/m15 `sidecars.json` is fresh, `build-agent` has `restarts: 2..3`, lastExit `heartbeat-stale memory.json ~4570 s old`, and `ready.json` stays 83-104 min stale. The restarted role never writes a record.

Findings in the supervisor (my code), all fixed in TS and promoted (seal promote11, exit 0), Rust twin edited (not yet compiled, see below):
- Wrong proof of life. The role's launcher (pid the supervisor owns) runs the real agent as an inner process; the beat thread (`.cache/f/ready/agent-beat.json`) carries the INNER pid. My rule counted a beat only for the child's own pid, so a busy, beating agent was judged by its silent record (`memory.json`) and restarted every 900 s. Now a beat written since the child started is the proof of life (`sidecarStaleNoteV1`: a record silent while that beat ticks means busy, nothing ends); a stood-still beat or silence without any beat still ends it. Shared fixture: 6 new cases (79 total), expected values generated by the independent python oracle.
- Orphans. Children are group leaders but only the leader pid was signalled, so an install/cargo/rustc child survived and kept locks. `signalSidecarTreeV1` signals `-pid` (whole group; `taskkill /T` on Windows) for TERM, KILL and stale-record retirement; Rust `send::signal` does the same (kill(-pid), fallback pid). Test: a grandchild `sleep` is gone after the signal.
- Silent hang. New schema constants `startDeadlineMilliseconds` 600000, `tailLines` 20, `tailLineCharacters` 240, `tailBytes` 16384. A child with no beat since its start after the deadline is ended with a typed note `start-stalled no beat <n> s after start, bound <n> s` and counts as a failed run (back-off keeps growing, no reset of failures). `sidecars.json` roles now carry `tail` (last 20 sanitized lines of the role log, bounded), so a hang is readable remotely. Fixture cases for `stalled` and `tail` (7+6) run in TS, Rust and the oracle.
- Lock wait (c): the repo install flight lock is an OS advisory lock (`try_lock`, released when its holder dies) with a bounded wait (`maximumWaitSeconds`) and typed timeout, in lane IN's module; a dead holder cannot keep it. The only way to hold it is a live orphan, which the group kill removes. No change made there.
- Code-snapshot fallback (run from the last sealed snapshot that worked) is not implemented: it needs the sealed-snapshot store contract of lane IN; open item.

Tests: TS sidecars 24 pass. Rust: `stalled_note`, `tail_lines`, `read_tail`, group signal, the rewritten `stale_note` and the slot wiring are written but NOT compiled or run yet (the coordinator stopped my cargo runs; one cargo at a time, the reinstall is stalled).

Workers still show the old `sidecars.json` (no `tail`) at 16:50: their daemons have not yet picked up the promoted code, so m02 is not verified yet. Next: when a worker restarts on the new code, read `roles[build-agent].tail`.

Daemon test hang: the daemon crate convergence tests sat at 0% CPU for 30-66 min in the test binary. Not yet isolated (needs a single bounded `--exact` cargo run); open item.

## Appendix 12: sidecars crate green, daemon hang narrowed

- `test -p semio-framework-replica-sidecars` (generation 564f31c2fde0): first run 7 of 8 passed. The real-process test still encoded the old "a beat of another process proves nothing" rule. Rewritten to the new rule (a beat written before the child started proves nothing; a beat written since whose loop stood still ends it with `heartbeat-stale agent-beat.json 3600 s old`). Second run: 8 passed, 0 failed (log `rust-test12.txt`), including the shared-fixture test with the new `stalled`, `tail` and `stale` cases. Rust twin therefore compiles and agrees with the TS and the python oracle.
- Daemon hang, narrowed from the killed run (`rust-test7.txt` vs the 26 listed tests, `daemon-list.txt`): 18 tests finished; exactly 8 never finished and all were "running for over 60 seconds" together: `selfcheck::two_scratch_daemons_boot_and_carry_a_file`, `stage_tests::the_stage_scenarios_agree_with_git_on_both_machines_after_every_round`, `tests::a_mass_delete_pauses_until_the_operator_confirms`, `a_restart_loads_the_saved_state...`, `a_second_daemon_on_the_same_worktree_is_refused...`, `the_tree_epoch_rises...`, `two_daemons_converge_in_both_directions...`, `tier_tests::the_watcher_and_the_sweeps...`. All of them boot real daemons. The `tests::` ones take a shared `serial()` guard, so one blocked holder at 0% CPU makes all the others wait with no output; their own `until(label, seconds, ..)` deadlines (20-120 s) cannot fire while the holder is blocked outside an `until` (a join in `finish()` or a boot call). The culprit test is NOT yet identified.
- Isolation run (`--exact`, wall-clock bound 240 s, driver `daemon-one.py`, results in `🗑️generated/collect-cx/daemon-one.txt`) is not finished: cargo keeps refusing (a peer reinstall changed the contract again, the stalled reinstall failed with exit 143 under memory shortage: need 2048 MB, short by about 5 GB), the driver retries every 30 s. No fix to the daemon tests yet; no further TS change, so nothing new to promote (last promote: promote11, exit 0).

## Appendix 13: deadlines for every blocking call of the daemon tests (written, not yet run)

Audit of the 8 hanging tests and their helpers (`🏃️daemon/🧪️tests/🦀️.rs`, `📡️.rs`, `📮️.rs`, `🔬️selfcheck/🦀️.rs`): every wait for a condition already had an `until` deadline; the blocking calls without one were (1) `Running::finish` and the tiers tests' `JoinHandle::join()` on a daemon thread that only ends when it observes the stop flag, (2) the same `join()` in the product `selfcheck::boot_proof` (so `repo` self-checks could hang too), (3) the `serial()` mutex wait, and (4) a daemon left running after a failed assertion (no stop on panic).

Changes:
- `selfcheck::join_within(handle, limit, phase)` and `STOP_LIMIT` (60 s): polls `is_finished`, errors `timeout: <phase> did not end within <n> s` or `<phase> panicked`; used by `boot_proof` and by every test join.
- `serial()` waits with `try_lock` (1800 s, then `timeout: waiting for the serial daemon guard`), still tolerant of a poisoned lock; the guard drops on panic.
- `Running` joins through `join_within` and its `Drop` raises the stop flag, so a failed test no longer leaves daemons behind.
The bounded whole-crate run (`daemon-one.py ALL 900`) is queued behind the capacity ledger; the verdict of the guilty phase will name itself when it runs.
