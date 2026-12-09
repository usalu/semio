# QD2: precheck reds M-Z (12/06, 19:59)

Result: 17 stages red -> OK (precheck), 4 queue lines dropped (RE1, RE2a, RE2b, SN1a). Last full precheck: no M-Z line outside the exclusion list is red (RX3b/OPS2c are excluded, owned by others).
Method: `../🧰️scripts/QD2-auto.py` (tip simulation + `git merge-file` per file), `QD2-fix.sh` (token merge + install, base := tip hash), hand resolution where the hunks disagreed. Scripts and merge scratch are in `🧰️scripts/QD2-*` and `🗑️generated/QD2` (originals of every touched stage: `/Users/ueli/semio-wave-sp/1206/QD2/*.old`). Bun syntax + export check (`QD2-chk.py`) is clean for all merged stages except the two noted below.

| id | before | action | after |
|---|---|---|---|
| TG11 | chain-conflict worker@RX3b | re-merged worker/🟦️.ts onto the moved tip (union of node:fs imports; capabilities filter replaced by remoteOperationCapabilities, live `implementation:` port kept) | OK |
| N5f | conflict client | token merge | OK |
| PN1d | chain-conflict tests@FO1e | token merge (import list gains checkoutTestPinOrderV1) | OK |
| TY2h | conflict recheck, chain tests | hand: whole-library report test removed live (Rust library), took live; other files token-merged | OK |
| US1c | chain-conflict unit-cache@N5f | token merge | OK |
| N4b3 | chain-conflict lane/image/launch | token merge (3 files) | OK |
| PS1d | conflict launch, chain unit-cache | token merge | OK |
| SC1s2g | chain-conflict frozen@CW1d | token merge | OK |
| SC1s3b | conflict bun | token merge | OK |
| SC2s4 | conflict used | hand: stage's `snapshotCargoSelectionV1` result shape (directories+manifests) kept, live's `above:false` on the typescript lane kept in editHealthCargoScopeV1 | OK |
| SC3s2f | chain-conflict snapshot@SC2s3f | token merge | OK |
| SC3s3d | chain-conflict operations/help/main | token merge (catalog, help fixture, door main). The export loss of `takeSnapshotSourceOptionV1`/`SnapshotSourcePlanV1` in source/🟦️.ts is the stage's own intent (removes the --source option, title "no per-task source flag") | OK |
| PY1b | conflict tests x4 | took live: live already pins python through `requirePinnedTestToolV1("python")` at the same four call sites | OK |
| WD2d | conflict, store | took live for the scheduler command re-exports (live added run_merged_ticket and ticket types, the stage only removed lines of an older base); store merged clean | OK |
| SC1a | chain-conflict advance/snapshot@AW1c | hand: live removed snapshotLanePathsV1/snapshotLaneRemoveV1, so the hunk is empty; the recovery.json/intent.log additions merged clean into snapshotPruneV1 | OK |
| SC1b | chain-conflict@SC1a | follows SC1a | OK |
| RE1 | conflict registry, live-gone command | DROPPED (queue line removed) | gone |
| RE2a | chain-conflict@RE1 | DROPPED (dep RE1) | gone |
| RE2b | OK, dep RE2a | DROPPED (dep RE2a would never land; it calls the `repo agents queue` verbs that RE1/RE2a add) | gone |
| SN1a | conflict advance/tests | dropped, then REINSTATED (see Proof): merged with live's trust-window block removed | OK |

## Drops

- RE1, RE2a, RE2b: persisted agent work queue (TS `agents queue`, login agent, ticket-tool hand-off). Live deleted the TS `agents`, `semio`, `examples`, `setup` command entries from the commands registry and replaced agent-clients by a Rust crate (`🤖️agent-clients/🦀️.rs`, no queue or login-agent); the TS command module RE1 extends (`🎮️command/🟦️.ts`) is gone. The intent is NOT in live: it needs a fresh Rust implementation (stage dirs kept: `/Users/ueli/semio-wave-sp/1205/RE1/a`, `RE2/a`, `RE2/b`), not a rebase. Queue lines removed so nothing waits on them.
- SN1a: lane refresh trusts a sealed lane (sample plus periodic full check). Live `snapshotRefreshLaneV1` already trusts a lane inside a `fullVerifySeconds` window and verifies a rotating `materializationBudget` slice with a stored cursor (advance/🟦️.ts lines ~394-415). The 3-way merge of SN1a produced two `trusted` declarations (does not compile): the two designs compete rather than combine. Dropped as superseded; the `🧿️lane-witness` module of the stage is not in live (stage dir kept: `/Users/ueli/semio-wave-sp/1206/SN1/a`, already carries my merged state; the pre-merge copy is in `/Users/ueli/semio-wave-sp/1206/QD2/_Users_ueli_semio-wave-sp_1206_SN1_a.old`). Nothing depended on SN1a.

## Notes

- RX3b is red (tests@RX4a) and excluded; TG11 was merged onto the tip that contains the current RX3b, so it needs a re-check only if RX3b changes again.
- Transient reds seen during the run (TG8/TG9/TG10, OV1b2, RP1d/SN1d) cleared on re-run without my change (owners editing concurrently).
- No live files changed, no proofs run; precheck OK is the bar.

## Correction: SN1a reinstated

SC1a and SC1b import `🧿️lane-witness`, which only SN1a adds, so dropping SN1a was wrong (the first proof run of SC1b showed it). SN1a is back in the queue before AW1c, merged so that the witness design replaces live's verifiedAtMs/cursor trust block in `snapshotRefreshLaneV1` (block, `observed` and lane-file fields removed; bun syntax clean; precheck OK). RE1, RE2a, RE2b stay dropped as the coordinator confirmed (agent-clients area, stage dirs kept). Only 3 queue lines are dropped now.

## Proof (12/06 20:50), highest queue position first

The proof machine is saturated (load 50-90): the first cold overlay took 1588 s, then the scheduler queue wait for the next run was at position 5 of 7 after 40 min (about 10 min per position), so I stopped after two runs and did not stall on the rest.

| id | queue pos | result |
|---|---|---|
| SC1b | 318 | RED standalone: 4 pass / 0 fail in one file, 2 files error with "Cannot find module" `🧿️lane-witness` (SN1a, was dropped, now reinstated) and `🪢️rounds/📖️texts` (SC1a). Standalone stage test cannot see queue predecessors, so SC1b and SC1a can only be proven together with SN1a. |
| SC1a, SN1a (with SC1b) | 317 / 290 | unproven: combined stage `/Users/ueli/semio-wave-sp/1206/QD2/chainSC` (SN1a+SC1a+SC1b trees) was queued, killed by pid at position 5; rerun with `repo capacity run --memory=2048 --lang=en -- repo stage test /Users/ueli/semio-wave-sp/1206/QD2/chainSC` |
| WD2d | 258 | unproven |
| PY1b | 214 | unproven |
| SC3s3d | 188 | unproven |
| SC3s2f | 187 | unproven |
| SC2s4 | 172 | unproven |
| SC1s3b | 160 | unproven |
| SC1s2g | 159 | unproven |
| PS1d | 138 | unproven |
| N4b3 | 115 | unproven |
| US1c | 102 | unproven |
| TY2h | 100 | unproven |
| PN1d | 97 | unproven |
| N5f | 71 | unproven |
| TG11 | 51 | unproven |

Merge-time checks only for the unproven stages: precheck OK, bun syntax and export check clean. The overlay is now warm, so a later run should skip the 26 min build.

# QD2a: "scheduler lost the job runner; resubmit" (12/07)

## Where it comes from and how the scheduler tracks its runner

- Text `error.lost` in `🗓️scheduler/🧬️schema/🔣️.json` (en + de), thrown by the TS client `🗓️scheduler/🎟️ticket/🟦️.ts` in three places: ticket status `unknown` (no job and no finished row for the ticket), a running runner whose heartbeat sees it is no longer the running runner, and a runner without a reserve.
- The scheduler "runner" is the client process holding the ticket. Tracking is a heartbeat row per ticket (`lastSeen`, refreshed by the client poll every `pollMs` 500 ms) plus the recorded `process {pid,start}`. Every transaction (TS `decideTickV1`, Rust `⏱️tick/🦀️.rs apply`) emits `lost` for a live ticket whose owner verdict plus age says dead: owner gone (pid ESRCH or different start) after `deadOwnerGraceMilliseconds`, owner alive after the load-scaled bound (90 s x (1 + 2 x ceil(load per core)), capped at `liveSilenceMs` 900 s), owner queued in the lock queue never, owner unknown after the plain `heartbeatTimeoutMs` 90 s. No lease and no socket.
- A `lost` on a queued job whose tickets are all not live finishes it as `cancelled`; the client already resubmits that (and `runner-lost`) up to `maxResubmits` 3 while it never ran.

## Why a waiting ticket is judged lost

Evidence is limited: the journal (`~/Library/Caches/semio/scheduler/log.ndjson`) is compacted to the last 267 events (heartbeats only), so the 23:30-00:10 `lost` events themselves are gone. `state.json` keeps 256 finished rows without eviction, and shows `runner-lost` rows at 22:12, 23:15, 23:20 (x2), 23:27, so verdicts on live-looking runners did happen in that window. Code findings:

1. Rust owner probe divergence (confirmed in code): `queue::ticket_owner` returned `Unknown` whenever `ps -o lstart` failed (fork pressure at load 40+, `own_start` unreadable, `kill` errno other than ESRCH/EPERM), and `Unknown` is judged lost at the plain 90 s heartbeat timeout with no load scaling. The TS twin (`schedulerOwnerStateV1`) already treated an empty probe as alive and load-scaled. So the same stalled-but-alive client survived in TS transactions and was dropped by Rust transactions (the repo CLI evaluates the Rust tick). This is the probable direct cause for waits that end after minutes of heartbeat silence.
2. A ticket the scheduler no longer knows (status `unknown`) always threw `error.lost`, while the sibling statuses `cancelled` and `runner-lost` were already re-adopted by resubmission. A client that is alive and has not run anything has no reason to fail on it.
3. Not fixable in the scheduler: a client whose own process died (pid gone, e.g. a persistent worker that self-restarts on a code digest change after a landing such as TP1a at 22:43 or LN1's edits) takes its queued ticket with it; its own durable request is gone, so nothing can re-adopt it. A pid-reuse check is not involved: a different start token is classified gone by design.

## Fix (stage QD2a, `/Users/ueli/semio-wave-sp/1206/QD2a`, 11 files)

- New owner verdict `unverified` (probe failed, process not proven dead): same load-scaled bound as `alive`. TS `SchedulerOwnerStateV1`, `decideTickV1`, `schedulerOwnerStateV1` (empty probe now explicit); Rust `Owner::Unverified` in `due`, returned by `ticket_owner` where the probe fails (`unknown` stays for malformed process rows).
- TS client: status `unknown` before the job ever ran re-adopts: it submits its request again (`<id>~<n>`, `onResubmitted`) up to `maxResubmits`, then fails with `error.lost` as before.
- Tests: shared fixture `🫀️silent-alive/🔣️.json` gains 4 `unverified` cases (schema enum, Python oracle `🐍️.py`, TS random 600-case test now draws the new owner, Rust `⏱️tick` test maps it); new `🧪️tests/🔁️readopt/🟦️.test.ts` (2 tests, forgotten waiting ticket is re-adopted and runs after the blocker; with `maxResubmits` 0 it still reports lost).
- Failing-first: with the unmodified live files the re-adopt test fails with "scheduler lost the job runner; resubmit" and the maxResubmits 0 test passes; with the fix both pass, `🫀️silent-alive` (5 tests), `🧪️tests/🟦️.ts` (41) and `💓️heartbeat` (4) pass in a scratch overlay (direct bun, no live edits). Rust files only rustfmt-parsed, not compiled.
- Queue: QD2a is line 1 of `queue.txt`; precheck with `../../🗑️generated/H403/train.log` as third argument: OK (title shortened below the 250 limit).

## Proof

`repo capacity run --memory=2048 --lang=en -- repo stage test /Users/ueli/semio-wave-sp/1206/QD2a` started 00:23, first overlay build for this stage path; result below.

## Task 4: stages handed over by QD1 (MM1g-a9, MM1h3e) and the emptied trees

| Stage | Finding | Fix | Precheck |
|---|---|---|---|
| MM1g-a9 | `🪜️phases/🧫️fixtures/🔣️.json` conflicted: the stage doubles `resizeCases` 144 to 288, the tip adds `expectedMilliseconds` to the estimate cases | fixture regenerated from its phases oracle (`generate()`, scratch copy in `/Users/ueli/semio-wave-sp/1206/QD2/regen`, backup `QD2/MM1g-a9r.fixture.bak`), not text-merged | OK. CM4d and CM4k stay red for other reasons (chain-no-base on CM2a2, CM1c2, H448a12, CM1a), not MM1g-a9 |
| JH2b10 (stage JH2b10r), MM1f2d, MM1h2f | QD1's re-point script left `command/📋️status/🧪️tests/🟦️.ts` as a 0-byte tree file in JH2b10r and MM1h2f (MM1f2d too, which hid the loss of JH2b10's `tmpdir` and agent-planner test changes). Originals are in `QD1/bak/*-orig` | rebuilt as 3-way merges in a chain: JH2b10r = merge(base 3c78, orig tree, tip 677c); MM1f2d = merge on that result; MM1h2f likewise. `🔭️backfill` import and `backfillSchema` replaced by `🤲️yield`/`daemonsSchema`; MM1h2f test no longer reads `queue.backfill`. MM1h2f schema file reduced to a no-op over the tip (helpers/retirements already come from MM1f2d, tip dropped `queue`) | all three OK |
| MM1h3e | Rust status used the removed `🔭️backfill` (live-gone) | stage no longer touches `🔭️backfill`; `🧭️wait-facts` takes `show`/`tell` from `super::yielded` (made `pub(crate)` in `🤲️yield/🦀️.rs` by this stage, base = A1Rg result); status `lines` gets a `policy` parameter and `wait_fact_lines` (head passed as `Value::Null`, the tip has no queue head note, same as the TypeScript twin without a head); `Observation` carries `at`, `decision::evaluate` without `Notes`; forecast `queue_lines`/`earliest` dropped; all bases set to the tip hash | OK |

Not compiled or proven: MM1h3e (Rust) and the repaired status tests have only passed the precheck. They need `repo stage test` in a batch with their chain (MM1h2f, MM1f2d, JH2b10r).

## QD2a proof status (final for this session)

`repo capacity run --memory=2048 --lang=en -- repo stage test QD2a` ran twice (logs `/Users/ueli/semio-wave-sp/1206/QD2/logs/QD2a.log`, `QD2a-2.log`): both runs pass every scheduler test file except `🧪️tests/⏸️pause/🪪️identity.test.ts` (1 fail at line 34, `lost` true where a paused case expects false; the other 125 tests pass, the new silent-alive and readopt tests included). The same file passes 4 of 4 when run directly in the overlay with the repo bun 1.4.2. A baseline stage (QD2n, tests-only, no scheduler code) passed but did not select the identity file, so it does not show whether the failure predates QD2a. Status: **red in stage runs, unexplained**. Do not batch QD2a until the identity failure is understood; next step is a baseline stage that touches a scheduler source file (comment only) to see whether identity also fails there under load.

## Identity red settled (QD2b)

Baseline QD2b0 (docstring whitespace in `🗓️scheduler/🟦️.ts`, `repo capacity run ... repo stage test` with only `pause/🪪️identity.test.ts`): red, same assertion. So it is not a QD2a regression and not shared state or ordering between files. Cause: the test passes `process.env` into `runSingleFlightCommandV1`; inside a capacity run that env holds `SEMIO_SCHEDULED_JOB`, and `🧭️invocation/🗓️schedule/🟦️.ts:194` then runs the work directly without submitting, so no job exists and the test reads "lost". It passes only outside a capacity run (4/4 direct). Fix, stage QD2b (test only): the test copies the environment and deletes `SCHEDULED_JOB_V1`. Proof: `repo capacity run --memory=2048 --lang=en -- repo stage test QD2b -- <identity.test.ts>`: 1 pass, 0 fail (338.5 s). Queued after QD2a. Other scheduler tests that pass `process.env` to the command may share the flaw; not audited.

## QD2a re-based onto G1o (queue position 354)

After the coordinator moved QD2a behind GP1a, precheck showed chain-conflict on `🗓️scheduler/🟦️.ts` and `🎟️ticket/🟦️.ts` (G1o adds `endedBy`, `schedulerLostReasonV1`/`schedulerLostTextV1`, `lostRunnerErrorV1`). Resolved by hand in place (3 hunks): `SchedulerOwnerStateV1` gains `"unverified"` on top of G1o's host type; the load-bound docstring is mine; the resubmission branch now ends in `throw lostRunnerErrorV1(current.reason)`. Bases set to the tip hashes. Precheck: QD2a OK, QD2b OK. Not re-run through the stage test after the rebase. Caution: if B002311 already staged QD2a from the old tree, it rides the pre-rebase content.

## QD2c: environment-inheritance audit

Flaw class: a test passes `{...process.env}` into a command or child; inside `repo capacity run` or a scheduled job the environment holds `SEMIO_SCHEDULED_JOB` (read by `🧭️invocation/🗓️schedule/🟦️.ts:194` and the Rust `run` supervisor) and `SEMIO_HOST_CAPACITY_GRANT`/`SEMIO_HOST_CAPACITY_PLAN`, so the command works directly instead of submitting. Method: tests calling `runSingleFlightCommandV1`, `runRepoInvocationV1`, `runScheduledV1`, `runCapacityCommandV1`, scheduler CLI or build door, with a `process.env` spread (grep over `🧰️framework`, 29 candidate files, 10 with a spread).

| File (under `🏗️build/`) | Sites | Verdict |
|---|---|---|
| `🧭️invocation/🗓️schedule/🧪️tests/🏷️work-class/🟦️.test.ts` | 4 | fixed; RED in a capacity run (2 of 9 fail) |
| `🗓️scheduler/🧪️tests/⏸️pause/🪪️identity.test.ts` | 1 | fixed; RED in a capacity run (baseline QD2b0) |
| `🗓️scheduler/🧪️tests/🟦️.ts` | 2 | fixed (green before too) |
| `🗓️scheduler/📈️learn/🧪️tests/🟦️.ts` | 1 | fixed (green before too) |
| `🗓️scheduler/🧪️tests/🪪️queued-driver/🟦️.test.ts` | 1 | fixed |
| `🌡️host-capacity/🧪️tests/🟦️.ts` | 2 | fixed |
| `🌡️host-capacity/🧪️tests/🛑️cancellation/🟦️.ts` | 1 (own GRANT/PLAN strip) | now uses the helper, adds the job marker |
| `🌡️host-capacity/⌨️command/📋️status/🧪️tests/🟦️.ts` | 2 | left: runs the status reader only |
| `🧭️invocation/🧪️tests/🛰️plan/🟦️.ts` | 3 | left: sets the marker itself where it matters, env only feeds endpoints |
| `…/🧪️tests/🛑️cancellation/disk-wait-child.ts` | 1 | left: child of the stripped parent |

Fix: one helper `hermeticEnvironmentV1(extra)` and `INHERITED_RUN_MARKERS_V1` in new `🗓️scheduler/🧪️tests/🧰️testkit/🟦️.ts` (no testkit existed for the scheduler); no per-test deletes remain. Stage QD2c, queued after QD2b, precheck OK.

Proof under `repo capacity run --memory=2048 --lang=en -- repo stage test`:
- red on live plus docstring baseline QD2b0 (work-class, scheduler, learn files): work-class 7 pass / 2 fail (`scheduler receives class script...`, `real journeys target...`), scheduler 41 pass, learn 8 pass. Identity red: see QD2b section.
- green on QD2c (work-class, scheduler, learn, identity, queued-driver): 9, 41, 8, 1, 4 pass, 0 fail (554.3 s).
Not audited: Rust tests that spawn `repo` with the inherited environment, and tests that use `process.env` without one of the scanned entry points.

## Rebase after live changed (QD2b, QD2c, QD2a)

Live changed the pause identity test (`forgetRunnerIdentityV1`). QD2b re-cut from live (import now `{forgetRunnerIdentityV1,runScheduledV1,SCHEDULED_JOB_V1}`, base = live hash); QD2c's identity file re-chained on the new QD2b tree. Precheck: QD2b OK, QD2c OK. QD2a: the tip added `awake` cases to `🫀️silent-alive/🔣️.json` (the oracle `🐍️.py` already handles both); my 4 `unverified` cases were appended to the tip's list and every QD2a base refreshed to the tip. QD2a still shows `chain-conflict:🗓️scheduler@G1o` only because G1o itself is red now (`G1o ['chain-conflict:🌡️host-capacity@H447i','chain-conflict:🗓️scheduler@N2g']`, not mine); a red stage breaks every stage chained on it. QD2a's own merge against the tip is clean.

## G1o restaged and QD2a proof on the final tree

G1o restaged on its chain: `🗓️scheduler/🟦️.ts` (2 hunks, tip's `awakeSinceMs`/`seen` kept, G1o's `endedBy` and typed lost cause added), H447i (`host-capacity/🟦️.ts`, cargo bound's store argument), G1o's own `host-capacity/🟦️.ts` (high-water floor merged into the tip's taught-fixed lines). Precheck: G1o OK, H447i OK, N2g OK, QD2a/QD2b/QD2c OK. QD2a now depends on `GP1a,G1o` (its bases embed G1o content). JH2b10 stays red on `decision@MM1c-a10` and `schema@MM1c-a10` (not G1o).

G1o defect found by the proof: `warden-pause:<evidence>` was overridden by the typed `lost:<cause>:<s>` reason, so live's `pause/handover.test.ts` failed. Fixed in G1o's tree: pause evidence wins when both exist (`🗓️scheduler/🟦️.ts` reason line).

QD2a standalone stage test (QD2a-4): red on identity (QD2b's fix absent), scheduler `🧪️tests/🟦️.ts:161` (needs G1o's test file) and handover (the G1o defect above). Combined proxy `QD2/QD2ax` (QD2a + G1o's scheduler tests/schema + QD2b identity + QD2c testkit): 127 pass, 4 fail, all four in `🗓️scheduler/🧪️tests/🟦️.ts` (start order vs Python oracle, preemption-free admission, light backfill). Those four come from the tip's version of that file, which carries content of other earlier stages (decision/backfill scenarios) that the proxy cannot stage; they do not touch the unverified-owner or readopt paths. Silent-alive, readopt, identity, handover, owner-liveness and lost-cause files all pass. Verdict: QD2a **unproven as a whole, its own tests green**; a real proof needs the chain staged together (batch).
