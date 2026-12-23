# 🚑️ Worker recovery, 2026-12-22 22:17 to 23:30

## Result

No worker was recovered. A landing freeze (until 2026-12-23 09:30) arrived before anything landed, and nothing was
restarted, released, collected or landed. Two fixes are prepared outside the live tree.

| | 22:17 | ~23:10 |
|---|---|---|
| Ready (records fresh) | 7 (m08, m10, m11, m14, m16, m18, m20), all but m08, m11, m18 also shown degraded or unserved | 7 (same) |
| Serving | 0 | 2 at one sample (m16, m20), both degraded; it changes with every edit |
| Ready, serving and withholding nothing | 0 | 0 |

## Causes shared by several workers

1. **"Promoting for 0 s" (ready workers get no jobs).** Read in code: `🔬️checkout-test/👷️worker/🟦️.ts` keys the seal to
   the replica cut. Any edit anywhere makes a new cut, `observe` finds no seal and no flight for it, and the verdict reports
   "since now". It is not one promotion that restarts. Each refresh also starts another `SEMIO_REPO_SEAL=promote` run
   (inferred standing load on every worker; not measured). `detectWorkerCheckoutTestsV1` passes no `previous` state port,
   so there is no fallback while promoting.
   **Fix:** package `serving-fix` F1-F3, merged onto today's live (2 files changed since it was packed, merged without
   conflict) in `~/.local/share/semio/serving-fix-stage`. **Not tested after the merge**; its gates were stopped.
2. **A held host stage blocks `tools` and `workspace`.** `fleet-host` and `worker-status` give no job capability, yet a
   held one stops the loop, so m07, m13 and m15 (native and repo-mcp passed) are not ready.
   **Fix (new):** `passable` flag per held stage plus `readyPassedOverV1`, in `~/.local/share/semio/held-pass-stage`
   (5 files). It releases no hold; `native` stays blocking. Tests in a private copy (`~/.hp`): held-stage suite with the
   Python model 10 of 10; degraded, degraded loop, resume pass; first-ready and refresh have one failure each, the same
   with and without the change. Main ready suite: see "Open".
3. **Holds.** `✋️holds/🔣️holds.json` holds `native`, `fleet-host`, `worker-status` fleet-wide on purpose (macOS grant not
   settled), owned by the install A rollout. Not released.

Replica lag is not a cause on the synced workers: all are at the hub's head (`g1-server` segment 1495). Only the
sync-held m03, m04, m05 (4, 19535 and 171649 queued events), m06 (44, store not mounted) and the dead m12 lag.

## Per worker

"Action" is empty of changes everywhere: only `ping`, `status`, `service`, `log` and store reads.

| Worker | Before | Cause | Action | After | Owner / next step |
|---|---|---|---|---|---|
| m01 | roles off | `SEMIO_READY=off` | none | unchanged | operator (leave) |
| m02 | stage-held native | hold; disk 13.7 GB | read | unchanged | install A rollout; disk: fleet-disk-load |
| m03 | loop not running | healer holds sync off; `build-agent` crash-loops (15 restarts) on half-updated code (`definitions.FleetQueueProtocol`) | read | unchanged | save unpublished manifests, then sync on (coordinator go) |
| m04 | loop not running | sync held off; `build-agent` cannot load a missing schema file; 19535 events queued | read | unchanged | as m03 |
| m05 | loop not running (Windows) | sync held off; tree does not start (`sealedFileV1` export missing) | read | silent 19 min | as m03, then complete the tree |
| m06 | no sign of life | **online, only reporting is broken**: daemon and execution worker run, `/Volumes/semio-store` is not mounted (`EACCES mkdir`) | read | unchanged | person at machine |
| m07 | stage-held fleet-host | hold | read | unchanged (serves, not ready) | fix 2 |
| m08 | promoting 0 s, degraded | cause 1; native stage failing; disk 11.6 GB | read | unchanged | fix 1; native: fleet-native-green |
| m09 | no record | never enrolled in the mesh | none | unchanged | person at machine |
| m10 | degraded | `build:neutral-child` exit 124 (native) | read | unchanged | fleet-native-green |
| m11 | promoting 0 s | cause 1; `worker-status` waits for a macOS permission | read | unchanged | fix 1; person (Allow) |
| m12 | no sign of life | boot fails: installed launcher refuses every call (`exact declared managed workspace generation path required`), loops on `boot.prev.mjs` | read | unchanged | person at machine |
| m13 | stage-held fleet-host | hold; disk 15.6 GB | read | unchanged | fix 2; disk: fleet-disk-load |
| m14 | promoting 0 s, degraded | cause 1; `semio-framework-repo-cache-custody` does not compile | read | unchanged | fix 1; fleet-native-green |
| m15 | stage-held fleet-host | hold | read | now `loop-failed` at fleet-host (not investigated) | fix 2; recheck |
| m16 | degraded | `dependencies` image needs 27890 MiB, 19040 free; cause 1 | read | unchanged | fleet-disk-load |
| m17 | stage-held native | hold | read | unchanged | install A rollout |
| m18 | promoting 0 s, degraded | cause 1; native: unresolved `super::readiness::unanswered` | read | unchanged | fix 1; fleet-native-green |
| m19 | retired | operator | none | unchanged | leave |
| m20 | promoting 0 s, degraded | cause 1; no adoptable green generation | read | unchanged | fix 1; fleet-native-green |
| m21 | stage-held worker-status | hold | read | unchanged | fix 2; person (Allow) |
| m22 | stage-held native | hold | read | unchanged | install A rollout |

## Held on purpose or broken

| | Workers |
|---|---|
| Held on purpose (hold, no fault of their own) | m02, m07, m13, m15, m17, m21, m22 |
| Off on purpose | m01, m19 |
| Broken, needs a person | m06 (store mount), m09 (enrolment), m11 (consent), m12 (launcher) |
| Broken, needs the manifest saves and a go to sync | m03, m04, m05 |
| Broken in code | m08, m10, m11, m14, m16, m18, m20 (serving: fix 1; native and disk: siblings) |

m15's new `loop-failed` appeared during the run and is not explained yet.

## Triaged blockers (read on the workers, nothing resolved)

- **g1-server-1245** (launcher refuses every call): confirmed in live, `🚀️launcher/📦️packages/🐹️go/📦️workspace-namespace/🐹️.go:443`.
  An existing `node_modules` target outside the declared store that is not classified as foreign state is refused, and the
  repair command goes through the same check. m12 has this error. A source fix cannot reach m12's installed launcher, so
  the manual step stays. The code fix is not written.
- **g1-m16-474 / g1-m11-364** (FleetHost, worker status): on m11 and m21 the host binaries exist, mode 0755, and
  `worker-status` runs, so "not executable" does not hold there now. On m16 the host is absent, `worker-status` exited 75
  and `tccd` logged requests for `tech.semio.repo` at 22:24. On m18 the service definition starts
  `SemioFleetHost.app`, which does not exist (exit 78, already blocker g1-server-1217). Creating it is the held
  `fleet-host` stage.
- **g1-m21-338** (macOS consent): for the user. `worker-status` needs access to the Documents folder; the exact dialog text
  was not read (no `tccd` line in the last 15 min on m21).
- **g1-m10-654** (no-progress watchdog ends a build only after 40 min): not changed; m10's run is a native fault first.

## Needs a person at the machine

These steps come from `worker-recovery-0622.md` and were not tried here. **Before m06, m12 or m21 comes back, its reverted
manifests must be saved or marked unreadable** (rule in that file).

- **m06:** `sudo launchctl kickstart -k system/tech.semio.fleet.store-mount`, then `mount | grep semio-store`.
- **m12:** `mv ~/.local/share/semio/launcher/bin/repo ~/.local/share/semio/launcher/bin/repo.old`.
- **m11, m21:** unlock and click **Allow** on the macOS permission window.
- **m09:** enrol it or drop it from the count.

## Packages in `~/.local/share/semio/`

`readiness-causes/c-waiting-reasons` and `b-failed-runs` are live (b: live has later additions on top). `a-sync-hold` is
clean but not landed (freeze). `consent-boot/package-4-sidecars` waits for the first native build after the promotion and
`package-3-boot` needs a rebase (both as reported by the coordinator, not re-checked).

## Open

- After 09:30: land `held-pass-stage`, then `serving-fix-stage` (`repo land <stage>` runs the gates). `serving-fix`
  restarts every sidecar role once; its own notes advise landing the `🍽️serves` schema first.
- Main ready suite (`🚦️ready/🧪️tests/🟦️.ts`) with the change: 75 pass, 1 fail (the Ready workspace roster test, also
  failing without it). Without the change one stall-limit test failed as well (timing). No new failure.
- Not fixed: m03, m04 and m05 cannot heal themselves while sync is held off; `why-not-ready` does not say that. The
  prepared, unlanded package `~/.local/share/semio/readiness-causes/a-sync-hold` adds it (7 bases still match live).

## Landing packages, checked 2026-12-23 00:00 to 01:00 (nothing applied)

### Stages in `~/.local/share/semio/`
| Stage | Content | State |
|---|---|---|
| `cache-hits/stage-landfix` | the `lock-sync` gate fix (another session's) | lands first |
| `serving-fix-stage-1` | 1 file: `checkout-test/🍽️serves/🧬️schema/🔣️.json` | tests pass against the old code |
| `serving-fix-stage-2` | the other 24 files | tests pass, see below |
| `held-pass-stage` | 5 files under `🛰️sidecar/🚦️ready/` | tests pass, see below |

All stage bases equalled the live tree at 00:30. `serving-fix-stage` (25 files) is the unsplit original of 1 and 2.
Do not use `serving-fix/files/`: its checkout test still says 2304 MB, live says 1536; the stages carry 1536.
No `-after-install-a` variant is needed.

### Install A's tree
`~/.ffab` is assumed (the owner has not confirmed it). It is a clone from 22 Dec about 16:20, older than live in places,
so merging into it directly gives conflicts that install A does not cause (all five held-pass files). The tree tested is
live plus the files of `~/.ffab` edited after 16:30, plus files only `~/.ffab` has (544 differ from live). Edits install A
made before 16:30 cannot be told from old clone content. None of the stage files differs through install A.

### Tests (one file at a time, private copies, base and merged)
- serving fix: 15 files on live and on the install A tree. Merged equals base except the added tests (checkout test
  49 to 59, sidecar runtime 5 to 6, new flight 1, live-exact 2 and 1). Six failures, all also on base: four in
  `remote-operation` (catalogue enum, `ProgressFixture`), one in `process-matrix`; `stream-verification.test.ts` was not rerun.
- held pass: 7 files on the install A tree. Merged: held-stages 10 pass (base 9); three failures (Ready workspace roster,
  first-ready, refresh), each also on base.
- Type check: **no verdict**. `repo land check` on the hub ran `debug-lines`, `dangling-imports` and `limits` green;
  `lock-sync` failed (expected, the check runs the live overlay code, so `stage-landfix` only counts once landed). No worker
  was eligible for the type check; the local fallback pushed memory pressure out of `normal` and was stopped. The landing
  runs the gate itself; if it can, run `repo land check` on `serving-fix-stage-2` beforehand on a quiet hub.

### Does a job still get to start with an edit every minute?
Yes. The proof only refuses when a file of the sealed closures (5224 files) differs, not when anything in the tree moves.
From the replica journal segments, last hour: 1302 edits, 10 of them to those files (last 24 h: 27405 and 490).
A job gets up to 3 promotions; hub `repo test-file` runs (not only promotions) took 14 s median, 43 s p90, 156 s p99.
Share of windows without a relevant edit, last 1 h to 24 h: 10 s 97 %, 60 s 88 %, 180 s 66 to 77 %, 300 s 45 to 65 %.
So all three attempts failing is well under 1 % up to 60 s per promotion and about 3 % at 180 s (more during bursts).
A live 15-minute watch (00:09 to 00:24) saw no change at all, so it says nothing about busy hours.
No change before landing. If refusals "could not be proven ... after 3 promotions" appear, the smallest change is the
policy value `proofAttempts` 3 to 5 in the `🍽️serves` schema. Worker promotion times are not measured.
Cost, not risk: every new replica cut costs a proof of about 2 s, and a job start can pay it twice.

### Landing order (only after install A's promotion, about 13:30)
1. `repo land ~/.local/share/semio/cache-hits/stage-landfix`
2. `repo land ~/.local/share/semio/serving-fix-stage-1`, then wait until every synced worker has applied it.
3. `repo land ~/.local/share/semio/serving-fix-stage-2`. All eight sidecar roles restart once (the sidecar schema changes
   every role's digest). This is accepted: once, at a chosen time.
4. 15 minutes of watching, then `repo land ~/.local/share/semio/held-pass-stage`, then watch again.
If a base moved meanwhile the landing refuses; repeat with `--rebase`. Never `repo land batch`.

### Watch for 15 minutes
- `repo fleet why-not-ready`: "promoting for 0 s" disappears; the serving count rises and does not fall below the start.
- Each worker's `serving.json`: verdict `sealed`.
- Agent log, `grep "sealed proof"`: `exact` counts rise, `unavailable` stays 0.
- `sidecars.json`: all roles running again within about 5 minutes; no new `Cannot find module` or `loop-failed`.
  `fleet-power` and `fleet-host` already restart over and over before any landing (below), so compare with before.
- Job refusals naming the proof; hub memory pressure stays `normal`.
- For held pass: passable held stages show as held in `ready.json` while the worker becomes ready; `native` stays held.

### Rollback
`repo land status` for the id, then `repo land rollback <id>` (stage 2 first, then stage 1; held pass on its own).
Roll back if a role crash-loops for more than 5 minutes, proofs report `unavailable`, or fewer workers serve than before.

### g1-m15 (first in the release order)
- The `loop-failed` seen about 23:10 is gone; its message was not kept, so the cause is unknown.
- Now `waiting`, `fleet-host` held on purpose, `serving.json` said `sealed` at 00:10.
- **Not healthy:** `fleet-power` and `fleet-host` are in backoff with 144 and 147 restarts, "Cannot find module
  `./🐧️linux/🎛️controllers/🟦️.ts`". The file is there with the hub's hash. Same message in role tails on m02, m08, m11,
  m13, m17, m18, m20, m21 (tail lines carry no time, so some may be old). Blocker `g1-server-1332`, cause not proven.
  Also event loop stalls up to 20 s and memory refusals. Check these two roles before releasing m15.

### Counts at 00:35
Ready 7 (m08, m10, m11, m14, m16, m18, m20), serving 2 (m14, m20, both listed as ready by `ready.json`). Unchanged by this
work: nothing was landed or restarted.

## g1-server-1332: why `fleet-power` and `fleet-host` keep restarting (read only, 2026-12-23 01:10 to 01:40)

**The missing module is old news.** The roles run from the live worktree, not from a sealed snapshot or an older capture
(replica topology, `root: worktree`). Each role log is only appended to, so `sidecars.json` keeps old lines while a role
prints nothing; the hub's `fleet-host.log` still shows errors written on 20 Dec. The lines fit `g1-server-1242`: m03
published importers on 22 Dec around 06:00 without this file, which is now there. m15 has it with the hub's hash. In two
samples no machine gained such a line, although m08 restarted once in between.

**The restarts are a code fault.** Both scripts leave when the replica daemon has not renewed their lease for 30 000 ms,
written into the script. The declared lease is 7 200 000 ms; the supervisor passes it as `SEMIO_FLEET_SIDECAR_LEASE_MS`
and the build roles and `fleet-mesh` use it. A daemon that lags more than 30 s therefore ends both roles with `exit 0`
(37 of 42 last exits on the fleet), and they are started again when it comes round.

| Machine | restarts at 01:11 | 155 s later | note |
|---|---|---|---|
| m08 host / power | 140 / 136 | 141 / 137 | one restart in the window |
| m15 host / power | 154 / 151 | 154 / 151 (also after 230 s) | in backoff: the daemon has not come round |
| m02, m11, m13, m17, m18, m21 | 29 to 173 | unchanged | running |
| m20 | 0 | 0 | running; old missing-module lines still shown |

So every machine's missing-module message is stale, and the restart counts are real but come from lag.

**Separate fault, not fixed (replica owner):** m15's replica daemon reports a loop lag of 211 s (`beat.lagMs`), its
`sidecars.json`, status and checkpoint were 3 to 5 minutes old, and its checkpoint is 267 MB. While it lags, m15 does not
restart roles or publish these records. A restart onto a new snapshot would not change either fault. Check this lag
before releasing m15 first.

**Fix, staged and not landed:** `~/.local/share/semio/sidecar-lease-stage` (the two scripts and
`🔋️power/🧪️tests/🫀️lease`). The test starts the real scripts over a temporary store and compares with a Python model: on
the old scripts 5 pass and 4 fail, with the fix 9 pass. Install A edits neither script. No type check and no suite check
yet. Land it on its own after `held-pass-stage` (`repo land ~/.local/share/semio/sidecar-lease-stage`); the daemon starts
the changed roles itself, so no restart step is needed. Trade-off: after a daemon crash an orphaned role now stays up to
2 hours, or until the next daemon's copy takes over its record.
Watch: `restarts` of the two roles stops rising, state stays `running`, `host.json` stays fresh. Roll back with
`repo land rollback <id>`.

## Type check, second attempt 2026-12-23 01:34

Still **no verdict**. `repo land check` on `serving-fix-stage` (stages 1 and 2 together; stage 2 alone lacks the `serves` schema) was stopped
after under a minute when memory pressure went to 2, during the walk that builds the scratch overlay (swap 16.2 of 17.4 GB).
No gate ran. Not retried; `held-pass` not started. Next attempt once swap has drained.

## Type check, third attempt 2026-12-23 01:37

Still **no verdict**. `repo land check` on `serving-fix-stage` passed `debug-lines`, `dangling-imports` and `limits`; `lock-sync` failed as expected.
No fleet worker was eligible for the type check, so it ran on the hub through the capacity gate (4096 MB); after about 5 minutes the memory guard
reported `danger` (01:42:48) and it was interrupted. Rust check and declared tests were not reached; `held-pass` not started.
The local type check does not fit this hub in its current state: it needs an eligible worker, or a hub with its swap cleared.

## Partial type check, 2026-12-23 01:50: stopped on the first file, nothing type-checked

`repo stage typecheck serving-fix-stage` on the smallest staged file (222 bytes). 397 s went on building the overlay
`~/.l/3f08/st-agent-b2f238`; within about 10 s of "type-checking 1 file(s)" the memory guard reported `danger` and the run
was interrupted. Peak resident memory of the command's process tree: 451 MB, which is the overlay walk; **the compiler's
need was not measured**. 143 924 pages swapped out. `serving-fix`, `held-pass` and `sidecar-lease` have no type check, full or
partial. Every user outside the stage of a changed export is itself a staged file (text search), so checking the staged
files would cover the direct importers. The overlay exists now, so a later run can skip most of the 397 s.

### Addition to the landing plan: memory
- The landing runs the full type check. It reserved 4096 MB, ran from about 01:37 to 01:42 without finishing and drove the
  memory guard to `danger`; the cache session's `stage-landfix` check did the same at its type check. **Without more free
  memory on the hub, or a fleet worker able to take the type check, the landing will stop at the same place.**
- At 01:57 the guard was calm with 14.9 GB available, but swap was 18.8 GB used and 1.6 GB free. Largest processes the
  repo does not own: `fseventsd` 6.6 GB, `SemioFleetHost` 5.8 GB, Claude 2.2 GB, Firefox 1.2 GB. Freeing these (restart or
  quit) is a person's call.
- With `stage-landfix` in the checked stage, `lock-sync` passes (cache session's run).

## Hub journal after the fseventsd restart

Probe edit at 03:58:14 on 23 Dec (fseventsd restarted 03:56:11): checking that the replica daemon journals it.
