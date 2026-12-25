# 🚑️ Worker recovery, 24 December 2026, 16:12 to 17:35

Measured with `repo fleet why-not-ready`, `repo fleet status --section=hosts` and each worker's `serving.json`. Not every worker is serving. **No worker is ready with nothing to say**: `why-not-ready` named a line for all of them at both ends.

## Table

Disk is GiB free (floor 24 GiB). "Serves" is the verdict of `serving.json` at 17:31.

| Worker | Before (16:15) | After (17:31) | Serves | Disk before → after | Cause now | Who has to act |
|---|---|---|---|---|---|---|
| m01 | off by operator | same | no | 8.6 → 9.0 | `SEMIO_READY=off` | user (leave) |
| m02 | `stage-held` | `stage-held` | yes | 14.2 → 32.5 | native held (macOS grant); old fault in `run-record` preflight | user: release the hold |
| m03 | loop not running | same | no | 19.1 → 16.6 | sync deliberately off, so the healer does not restart the loop (`sync-held`) | user (unpublished work) |
| m04 | no sign of life | same, 337 min | no | 90.6 (stale) | Linux daemon dead: boot program holds a defunct child, last starts "not ready after 900 s"; sync off | user (unpublished work) |
| m05 | no sign of life | store writes again; loop not running | no | 116 (stale) → 41.4 | mesh entry stale, the call returns nothing | user: `restart-mesh` on m05 |
| m06 | no sign of life | rebooted 16:40 local, loop not running | no | 46 → 46.9 | replica alive, sync off | user (unpublished work) |
| m07 | workspace fails (lock) | promoting | not yet | 27.9 → 20.6 | lock file arrived (identical to hub); workspace retry pending, `cargo`,`run` withheld until it passes | none |
| m08 | loop not running | same | no | 12.9 → 14.9 | build agent crashed 82×: `land-policy-invalid:"/gates/sideBySide is required"` | `fleet-native` (sent) |
| m09 | never enrolled | same | no | – | never enrolled | user |
| m10 | loop not running | same | no | 35.2 → 29.9 | sync deliberately off | user: may it be switched on? |
| m11 | workspace fails (lock) | workspace fails, lock is current | yes | 26.5 → 23.7 | last retry failed because files changed in the live checkout during the run; `cargo`,`run` withheld | retries itself |
| m12 | no sign of life | same | no | 9.0 (mesh) | boot exits at once: `exact declared managed workspace generation path required` | user (repair on m12) and `fleet-native` (sent) |
| m13 | loop not running | same | no | 22.7 → 18.9 | sync deliberately off | user (unpublished work) |
| m14 | `replica-catching-up` | same | no | 20.6 → 34.3 | promotion of the new implementation failing since 08:38 local (6 attempts, no error line) | `fleet-native` |
| m15 | workspace fails | same | yes | 27.5 → 26.0 | duplicate key is stale (manifest identical to hub, key once); then stage deadline after 4215 s; `cargo`,`run` withheld | retries itself; `fleet-native` if it times out again |
| m16 | native fails (disk) | withholds nothing | yes | 40.1 → 22.6 | dependencies image needs 27.2 GiB, 22.6 free; native is also held | user: release native; disk |
| m17 | `stage-held` | `stage-held` | yes | 7.9 → 13.5 | native held | user |
| m18 | native fails | withholds nothing | yes | 17.4 → 15.3 | recorded compile fault is from 22 December; native held, so it is not retried | user: release native |
| m19 | retired | retired | no | – | retired | none |
| m20 | dependencies, green not adoptable | same; `memory-low` at the last read | yes | 17.8 → 16.3 | native fault from 22 December, native held | user: release native |
| m21 | workspace fails (lock) | workspace fails | yes | 105 → 106 | files changed during the run; lock current; `cargo`,`run` withheld | retries itself |
| m22 | `stage-held` | `stage-held` | yes | 37.1 → 36.1 | native held; old fault in `cargo-grant` preflight | user |

## Done

- **Disk.** Dry runs on m02, m08, m14, m16, m17, m18, m20. Only m16 had something in the routine classes: 2.5 GB of aged overlays, collected. `cache-images` and `build-outputs` showed nothing unused (m14: 0.09 GB of young build output). The disk changes on other machines are not from this session. m08's dry run was never answered, because its build agent is the role that is down.
- **m17, not collected.** A dry run of `repository-partitions` frees 3.07 GB (rebuildable `products` and `diagnostics`; the 8 GB `rust` partition is held). That class was not among those named for this task.
- **Sent to `fleet-native`:** m08, m12, the build agent crash-loop, m14's failing promotion.
- **Restarts.** None by this session. The healer had already run `restart-ready` on m08 twice, which cannot help while the policy file is stale. No machine with a hold was touched.
- **Blocker** `g1-server-1379` (m08).

## Holds: deliberate, not faults

`✋️holds/🔣️holds.json` holds `native`, `fleet-host`, `worker-status` and `self-reinstall` for every origin (`released: []`), reason: the macOS grant of the machine is not settled. That is the whole cause of `stage-held` on m02, m17, m22. It also keeps native faults of 22 December on m14, m16, m18, m20 from being retried. **Releasing `native` is the largest open lever.**

`replica-catching-up` on m14 is not a configured hold. It was still reported after more than an hour, so treat it as a fault; why the 38 events did not apply is not established.

## For the user

1. After the macOS grant: release `native` (at least m02, m17, m22, m14, m16, m18, m20).
2. m12: run the workspace repair on the machine itself.
3. m05: restart the mesh on the machine.
4. m10: who switched sync off? The healer switched it on at about 00:24; it was switched off again about 9 minutes later, marked deliberate. No record of who was found.
5. m03, m04, m06, m13: they stay out as long as the unpublished-work hold stands.

## Saved

`~/.local/share/semio/m08-land-policy-2026-12-24/` holds m08's two differing land files (`policy.json`, `engine.ts`); their content is in no store blob that was found (policy) and in no commit.

Scripts: `recovery-evening-logs.py`. The raw worker logs were deleted after use.

## Addendum, 18:00 (supersedes the rows above for m07, m08, m11, m15, m21)

- **Workspace stage, m07, m11, m21: no attempt has passed yet.** All three hold `♻️mit-bestand`, `🌎️hub` and `🏢️semio-tech` `bun.lock` identical to the hub. `✏️s/bun.lock` is their 16:59 copy (no nest entry), not the hub's of 17:25.
- **The "planning snapshot … files changed" line is a notice, not the cause.** In the failed attempts of m07 and m21 the error above it is `plan-grant-unfundable`: the host capacity broker could not fund the plan in memory. m21 hit it three times in a row and calls it deterministic. Owner: `slots`. m21 was in a new attempt at 17:59; m11's newest finished log still shows the old lock error.
- **m08 is not repaired.** `restart-replica` and `rebaseline` both ran (18:00 local: `already: true`, the marker of an earlier rebaseline counts as resynced). Its two land files and two operations files still differ from the hub. No mesh verb that was tried re-sends them. Copies of all four are in `~/.local/share/semio/m08-land-policy-2026-12-24/`. Owner: `fleet-native`.
- **m15** stopped serving at 17:59: promotion failed 4 times since 17:41, "exited without an error line", as on m14. Owner: `fleet-native`.

## State at 18:12 (`why-not-ready` and `serving.json`)

| Worker | State | Cause / who acts |
|---|---|---|
| m07, m11 | serve their sealed code; workspace stage still degraded (cargo and run withheld) | `plan-grant-unfundable` (m07's last attempt 16:40); m11's newest log carries no new failure. `slots` |
| m21 | ready, promoting | the earlier workspace failures were retried; no longer the blocker |
| m15 | `stage-held` | the global `native` hold now covers it; user |
| m16 | native stage fails again: dependencies image needs 27890 MiB, 19040 free | disk; no routine reclaim left |
| m18 | native stage compile error `super::readiness::unanswered` | `native` hold keeps it from retrying |
| m20 | working in dependencies: live tree not promotable, green generation incompatible (`memory-low` at 18:02) | `fleet-native` / `slots` |
| m08 | unchanged | see below |

**m08 after 25 min:** daemon alive, beat step `apply`, the four files still stale. Its `health.json` reports "80 heads were in neither the register nor the queue", re-enqueued, and `newer-code.json` holds an old self-check failure. Build agent has crashed 100 times on `land-policy-invalid`. Owner: `fleet-native` (replica), no further mesh verb to try.

## m14, correction from `fleet-native` (not re-checked by me)

- "boot.sh differs, raise bootVersionV1" only refuses to replace the installed boot program. It is not the promotion failure, and raising the version belongs to the rollout with the user.
- This morning's fallback (08:53) was the daemon failing to load `typescript`. The promotion failure without an error line is not diagnosed.
- Retry m14 after `fleet-native`'s `repo-cli`/`repo-mcp` compile fix (E0061) has landed. Not done yet.

The "Parked: m08" section that stood here is replaced by the second section below.

## Cache server memory (22:05)

Samples every 10 minutes (`cache-memory-watch.py`, still running as a background task of the recovery session):

| pid | sampled | footprint first → peak (GB) | peak JS heap (GB) | digests live | digest slots first → peak |
|---|---|---|---|---|---|
| 57703 | 18:24–20:26 | 0.8 → 2.5 | 1.7 | 862678 → 912281 | 862886 → 1315447 |
| 10395 | 20:37–20:57 | 1.0 → 1.6 | 1.2 | 915047 → 918489 | 917874 → 926013 |
| 57996 | 21:07–21:58 | 0.8 → 1.9 | 2.2 | 919394 → 932783 | 919559 → 1034316 |

- **Found and fixed (staged):** `setMeta` gave a row's digests back before taking the new ones in. During a full scan freed ids are parked, so every unchanged digest got a new one: 863k → 1,315k slots with about 885k live. Stage `cache-digest-churn-stage`; the new test reads 2,000 unchanged records twice under an open pass: 12,001 slots before and after with the fix, 36,001 without.
- **Not found:** why the old process reached 5 to 7 GB after four hours. The growth above explains tens to hundreds of MB. None of the processes since the restart passed 2.5 GB. Each lived about two hours at most, because a newly promoted build takes over (about 20:28 and 21:00, no gap, not restarted by me), which also resets the memory. JS heap swings by more than 1 GB between samples, so much of it is collectable.
- Next step for whoever takes it: a heap snapshot of a process older than three hours, during a full scan.

## m08 and the receive-only replicas

- **Measured:** g1-m02 had an empty queue, `files == expected` and still `rebaseline: true` after a daemon run of 8.5 h, its beat in the content compare. g1-m08 shows the same marker and empty queue. 16 of 19 reporting machines showed `sync: false` at about 18:35, most of them with a queue still to apply.
- **Cause, reproduced in a test:** lifting the marker needed every journal read to its newest entry and an empty queue, and the check reads new entries before it looks. While peers publish, it is never true. A replica that stays receive-only publishes nothing.
- **Fix (staged, Rust):** `rebaseline-lift-stage` records each origin's head when the marker first asks and waits only for what was written up to then. New test fails without it, passes with it.
- **Inference, not shown:** g1-m08's four old files were written 22 December and their content is in no journal. A marker older than that would treat them as edits made after it and keep them. The marker is protected, so its age is unread. Whether they are then published or set aside after the lift is not tested: the fix is not claimed to repair them.
- **Not done:** the TypeScript replica's twin of this rule was not examined. The "80 heads in neither register nor queue" line is the engine's self-repair report; its origin was not traced.
- **Reaching the machines** needs the new replica binary, which is the rollout that waits for you.
- The engine `scenarios` tests have 9 failures on the unchanged code (burst-in-slices, lifted-retirement resync, put-without-base, receive-only restart holds, register far behind, ordered rebaseline, round limit, many new files, content-compare sweep). The daemon's lib tests do not compile (`retry_gap` missing).

## m07, m11, m21 (about 19:34)

No passing workspace stage seen. m07 and m11 are ready but degraded (m11 stopped by the 6,275 s deadline at 19:18); both serve. m21 is promoting after a `Cargo manifest refused` failure at 19:19.

## Evening: hub publishing gap and missing files (24 December, 23:54)

- **Promotions:** g1-m07, m11, m15, m17 and m18 reported serving at about 23:05.
- **m17 reverting three landed files at 21:11:** the replica itself. Its log shows `Published 3 change(s) after 1147024 ms`, so a 19-minute publish slice sent content read before the hub's 20:59 publish, with the hub's new content as base (inference from log and journal). No repeat seen.
- **Six files where a worker's version was newer:** ShellHost mode windows and World3dHost modelling already contained it. Merged the other four (view-model plus its test file from m15, wgpu keyboard, World3dHost modelling test, stdio-xlsx boot test). stdio-xlsx test passes; `view-model` compiles with its tests (the test itself has not run to a result); World3dHost modelling: 46 of 47 pass, `names theme tokens` fails (not in the merged hunk). The wgpu keyboard merge is not compiled.
- **Of the 14 saved files:** `🏢️semio-tech/bun.lock` and `✏️s/bun.lock` hold the hub's version from 20:59, not m14's from about 17:00. Left as they are (lockfiles). The `🧊️3d/🔨️modules/🏠️host.json` fixture is deleted on the hub and was left so.
- **Never-sent new files:** 333 placed (m15 126, m01 117, m14 36, m17 27, m07 12, m11 9, m18 6); list and the remaining references in `missing-targets-2026-12-24.md`. Files that nothing imports are not found by this; the full listing comparison was not done.
- **Missing-half placer:** had been stopped with the 08:27 halt; started again (contract guard clean, creates only new files). It skips `🦑️repo`, `🏃️process` and build paths, so those still need hands.
- **g1-m02 publishes nothing:** its attestation says `publishGround: unsealed`, the state the hub was in. Not restarted by me. m03, m06, m10, m13 report `basis`.
- **GitKraken and the hub's 9.2 GB pack:** the live source keeps a pack check's progress and verdict across a timestamp change (`objectsum::pack_turn`), so the fix is in the next binary. Whether the running hub binary lacks it was not checked.
- **Not done:** the cause of m20's `exit 130` boot exits.

## Handover, 25 December 04:00

### Worker states

| Worker | Finding | Done | Next |
|---|---|---|---|
| m21 | Workspace stage fails with `Bound retired graph namespace changed` (`service-failure-07c1ef36.txt`). Inferred cause: an interrupted cache retirement records `dev:ino:mode`, and a re-attached image gets a new device number. The record is protected and was not read. | Fix landed 02:54 (`retirement-device-stage-20261225T015435-507ea9`), files on m21 at 03:14. Failed again at 03:18 and 03:51; the failure count rose 10 to 17 since 00:30, so the resident service probably never reloaded the new code. `restart-ready` called at 03:52; no result yet. | `repo fleet why-not-ready m21`, then read `ready-log-workspace-failed.txt`. Count reset and same error: the inference is wrong or incomplete. Count 18: the old service still runs and must be ended. |
| m07 | `.cache/b/n/fixed.dmg` still attached or held after 120 s. Holder unknown: no gate verb names it. | `end-orphans`: 0 orphans, nothing else freed. `image-holder-stage` (names the holder in the error; it does not free it) waits in TS batch 4, not on live at 03:56. | After it lands, read the `Attached` or `Held open by` line in `ready-log-workspace-failed.txt`, then free only a proven leftover of ours. |
| m11 | `Daemon shutdown failed: missing caching.daemon.service-required`; the attempt before was stopped by the deadline after 10902 s. Not investigated. | Nothing. | Find `caching.daemon.service-required` in the caching daemon and read `g1-m11/ready-log-workspace-failed.txt`. |
| m16 | Held `native`, last fault of 22 December (disk image needs 27890 MiB). Withholds no capability now. | None needed. | None. |
| m18 | Held `native`, last fault of 22 December (compile error gone from live). Withholds no capability once the probes finished. | None needed. | None. |

A held stage withholds a capability only if its probe fails (`🚦️ready/🩹️degraded/🔬️probe`); before the first probe round after a restart it withholds all of them. The coordinator saw m02 pass a cargo check while held.

### m02 sealing

- m02 attests `publishGround: unsealed` and sends nothing. Not restarted, nothing changed on it.
- A walk for files written there since 24 December 09:06 was stopped unfinished: 129589 folders listed, 19694 left, 6196 recent files, 231 differing in size from the hub (177 missing on the hub). Same-size differences were not compared.
- List: `m02-differing-files-2026-12-25.tsv` (path, size on m02, size on hub, mtime).
- Next: `python3 walk-worker-recent-files.py g1-m02 1798096000000 m02-walk-state-2026-12-25.json` (resumes), save the differing versions with the `read` verb, then `repo fleet mesh call g1-m02 restart-replica`.

### Rust scan

Done on 24 December: `missing-targets-scan.py` covers `mod`, `#[path]` and Cargo members, results in `missing-targets-2026-12-24.md` (124 references open). After placing `nest` files, `cargo metadata` of the root, hub and framework workspaces still ended with exit 0.
Next: `EVERYWHERE=1 python3 missing-targets-scan.py` from the repository root.

The cache memory sampler and both waiters are stopped. The 7 GB cause of the cache server is still open.
