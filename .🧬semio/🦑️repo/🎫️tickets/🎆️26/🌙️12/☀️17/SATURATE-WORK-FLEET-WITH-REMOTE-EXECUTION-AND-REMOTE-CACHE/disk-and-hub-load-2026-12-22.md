# Disk and hub load, 2026-12-22 (22:17 to 23:18)

## Result in short
- Hub: free 40 GiB at 22:21 (34 at the low point), 74 to 78 GiB from 23:00. Load 51/42/39 at 22:21, 36/39/43 at 23:17. Swap 9.2 GB at 22:21, 10.5 GB of 11.3 at 23:17. **Load is not clearly better and memory is worse.**
- Workers: **no disk space was freed on any worker by this session.** Several are still below 24 GiB (table below). Reason: the safe collector classes find nothing, the space is in `.git` packs and live cache images.
- Two data-loss or waste bugs found; fixes are staged or filed, none landed (landing freeze until 2026-12-23 09:30).

## Free space per machine (GiB; `fleet status` at 22:21, mesh `status` at 23:14 and 23:16)
| machine | 22:21 | 23:14 | 23:16 |
|---|---|---|---|
| g1-m02 | 12.7 | 11.7 | 11.4 |
| g1-m03 | 16.3 | 12.3 | 11.1 |
| g1-m07 | 23.0 | 19.1 | 18.8 |
| g1-m08 | 11.0 | 9.0 | 13.8 |
| g1-m13 | 18.5 | 12.9 | 20.2 |
| g1-m14 | 25.5 | 22.3 | 23.2 |
| g1-m15 | 31.2 | 31.3 | 31.2 |
| g1-m16 | 22.5 | 32.2 | 32.1 |
| g1-m20 | 24.7 | 22.1 | 21.7 |

The release machines m15, m20 and m14 are all above the 18.8 GB the release plan needs. Changes on m08, m13 and m16 are not from this session. g1-m01 is off by operator decision; g1-m19 is retired.

## Why workers stay low
1. `.git/objects/pack` is 18.05 to 18.2 billion bytes (about 16.9 GiB) on workers, 8.8 GiB on the hub: a superseded 8 GiB pack is still listed as current (`git-pack-duplication-2026-12-22.md`, blocker g1-server-1323). Removing it needs the user's decision.
2. Cache images (`d`, `p`, `o` below `.cache/b`) are live or leased; `repository-partitions` reports them held.
3. `unit-cache` fails on m02, m07, m13, m14 with its reason cut off (blocker g1-server-1324).
4. Cursor's search index in `.git/cursor/crepe` takes up to 2.8 GB on some machines (not ours, not touched).

## Collector runs
- Dry run, default classes, 22:21 (m02 m07 m08 m13 m14 m16 m03): only `overlays` reported space (33 to 37 GiB logical), and that space is the bug below. All other classes 0, except 0.2 MB of leaked images on m14. m03 did not answer.
- Dry run, named classes without `overlays`, 23:05 (m02 m03 m07 m08 m13 m14 m15 m20): only `repository-partitions` reported space: m20 3.11 GB, m02 2.02 GB, m07 1.88 GB. m03 did not answer.
- Real run `repository-partitions` on m20, m02, m07, 23:14: all `done`, **0 bytes freed**.

## Bug: `overlays` deletes mounted volumes (blocker g1-server-1319)
`~/.l/<id>/x` is the `darwinCompilerParent` partition with mounted volumes. The routine class `overlays` lists it as `aged` and would remove it. **Do not run `repo fleet collect` with default classes or with `overlays`.** Staged fix: `overlays-mount-safety.patch`.

## What was removed on the hub
| what | how it was shown to be unused | effect |
|---|---|---|
| 40 `git fsmonitor--daemon` processes | watched a directory below `$TMPDIR` with a test prefix (`replica-git-`, `replica-gate-`, `adopt-`, `chaos-`, or `$TMPDIR` itself), older than 30 min (69 min to 2 h 46), none watched anything below `~/Documents`. Parent pid 1 is normal for these. **Limit: I did not check whether a test still ran against those repositories**; a git monitor is only a cache and restarts on demand | 40 FSEvents streams fewer |
| 14 attached disk images | backing file no longer existed, `lsof` showed no holder, 20 KB used each, detached without force. The creator pid in the path was dead for 11; the 3 below `/private/tmp/claude-501/w` carry no pid | 14 mounts fewer, no measurable space |
| `~/Library/Logs/semio-fleet-relay.log` | stdout/stderr of the fleet relay (pids 28270, 28271): JSON progress lines. I found no code that reads it (searched the repository for the path). **Limit: I kept only the last 20 MB; the older 7.2 GB is gone and was not searched first** | 7.2 GB freed |

The rest of the hub's gain (about 30 GiB) was freed by others; I do not know by whom.

## Git pack retirement: authorised, then withdrawn
- 22:53:59 I authorised retiring `pack-7f7b76c2...` through `authorisePacksV1` (all 2,729,383 objects are in the hub pack `pack-f7b79263...`, checked with `git show-index`).
- 22:54:12 the hub daemon published **one** delete: the 19-byte `.keep` (hlc 1797976452172-000000-g1-server). `.pack`, `.idx`, `.rev` were not published.
- 23:01 authorisation removed and the `.keep` restored on the hub from the store blob.
- 23:18: the register still shows the delete as the newest entry for the `.keep`; no new put was published. Workers that applied the delete lack that marker file. It only protects a pack from repacking, and `gc.auto=0`. It can be restored: blob `4473219c...` in the store.
- No pack data was removed on any machine.

## Hub space not reclaimed (not mine to delete)
`du` of the home: `.ff` 64 GiB, `.ffbase` 50, `.ffab` 50, `.ffm` 32, `.sv` 18, `.sx` 2 are full repository checkouts, several written on 2026-12-22, so they may hold unlanded edits. `.l` 94 GiB holds live lanes and mounted volumes. APFS clones make these figures larger than the real use. `.bgm` (7 GiB, 2026-10-26) looks like old build scratch and was left.

## Hub load (23:17)
CPU by kind (% of one core; 1000 = all 10): bun (roles, tests, tools) 499, `fseventsd` 141, Claude app and sessions 84, replica daemon 58, Spotlight 24, other 84. Memory: bun 5.8 GB, `fseventsd` 5.3 GB, Claude 1.2 GB, replica daemon 1.0 GB. `fseventsd` needs an admin: `fseventsd-hub-2026-12-22.md`.

## Open
- Land `overlays-mount-safety.patch` after 09:30.
- User decision on the superseded pack (about 8 GiB on every worker).
- Admin: `sudo killall fseventsd`.
- Fix the hidden `unit-cache` error, then collect again.
- Stop test repositories from starting git monitors (g1-server-1325).
- Sidecars on the hub run old code (health 6 h); no role was restarted because of the freeze.

## Update 2026-12-23 00:18

**Units:** `df`, `fleet status` divided by 2^30 and mesh figures here are GiB. The release floor 18.8 GB is 17.5 GiB. The sentence above that m15, m20 and m14 are "above 18.8 GB" held at 23:16 and no longer holds for m20.

### g1-m20: below the release floor
| time | 22:21 | 23:14 | 23:16 | 23:58 | 00:01 | 00:11 | 00:14 | 00:18 |
|---|---|---|---|---|---|---|---|---|
| free GiB | 24.7 | 22.1 | 21.7 | 17.2 | 17.2 | 17.1 | 16.1 | 15.7 |

- Average loss about 4.6 GiB per hour, in steps. At 00:18 it is 1.8 GiB under the floor, so **it is not usable for the release at 14:00 unless something changes**.
- Confirmed new growth: a dependency image being created, `.cache/b/birth-895ba3aa8a5c2d4c8d5a88d4` (1.8 GiB and growing). The readiness loop is in stage `native` with 3045 attempts, last exit 1 ("no green generation of darwin-arm64 could be adopted"). That the loop's retries create the image is my inference. The other roughly 7 GiB lost since 22:21 are **not attributed**: the partition scans on m20 are cut off by their time budget, so two snapshots cannot be compared.
- Not caused by the 23:14 `repository-partitions` run: it removed nothing.
- Safe classes: dry runs report 0 bytes (`content-store`, `ticket-output`, `leaked-images`, `leaked-processes`, `worktree-cache`, `cache-images`); `build-outputs` and `repository-partitions` did not finish before the request expired at 00:11, and at 23:14 the real `repository-partitions` run freed 0. Nothing was run. Only the superseded pack (about 8 GiB, user's decision) or stopping the retry loop (role work) would help.
- g1-m07: 12.0 GiB at 00:18. g1-m14 20.9, g1-m15 27.7.

### Hub swap and large bun processes (00:18)
Swap 16.7 of 18.4 GB. 38 to 44 bun processes, 5.0 to 7.2 GB together. Over 200 MB:
| pid | MB | age | what | parent |
|---|---|---|---|---|
| 52855 | 1368 | 20 min | cache sidecar (role) | role supervisor 50518 |
| 79693 | 621 | 4 min | `repo land check …/cache-hits/stage-check-all` (session fleet-cache-hits) | its own `repo land check` |
| 28271 | 515 | 1 h 30 | fleet relay | fleet host app 28270 |
| 60550 | 466 | 14 min | `repo cache gc --reclaim=7.5 GB` | door kernel 60449; who started it is not determined |
| 88120 | 359 | new | owner-pool child (pool role) | pool sidecar |
| 50520 | 235 | 7 h 51 | healer sidecar | replica daemon 47280 |
| 67093 | 233 | 10 min | agent sidecar | agent supervisor |
| 67282 | 208 | 10 min | graph sidecar | agent sidecar |

None is left over: each has a living parent that accounts for it. None belongs to this session and none was ended.

### Staged fixes (nothing landed)
- `overlays`: `~/.local/share/semio/disk-stage/overlays`, patch `overlays-mount-safety.patch`. New tests 0/5 before, 5/5 after (system `python3`, locked test Python missing). About 9 other tests fail with and without the change. Typecheck not run; real mounts not tested.
- `unit-cache`: `~/.local/share/semio/disk-stage/unit-cache` makes the failure reason visible. **Why the collector fails on the workers is still unknown.** Typecheck fails with 13 errors in importing files that are not staged; whether they exist live is not checked.
- git monitors in tests: `~/.local/share/semio/disk-stage/fsmonitor-tests`. Replica and chaos suites not run.
- Details: `staged-unit-cache-and-fsmonitor-2026-12-22.md`.

### g1-m03 and g1-m04
Both stay unable to answer the collector until their sync is turned on again, which needs their unpublished files saved and an approval (handed to Fleet: bring unready workers back).

## Update 2026-12-23 00:45: content store, m20 samples, what fills `~/.cache`

- Real `content-store` collection on g1-m20, g1-m07 and g1-m16 at 00:32: state done, **0 bytes freed on each**. The result carries no reason, so it does not tell "nothing to free" from "lock not taken".
- g1-m20 free space (GiB): 24.7 (22:21), 22.08, 21.74, 17.21 (23:58), 17.14, 16.12, 15.7 (00:18), 14.25, 12.18 (00:32), 15.21 (00:32), 14.7 (00:40 to 00:48). The floor is 17.5 GiB (18.8 GB). A 15-minute watch reads the hub's copy of m20's `host.json` and alerts below 9 GiB.
- What fills `~/.cache` on g1-m20 (53.5 GB, row `home:.cache` of the disk census): **not determinable read-only from here**. Looked at: the disk census in `fleet mesh call g1-m20 status` (top-level rows only; its `user-cache` category is 6.2 GB and partial), the records under `/Users/Shared/semio-store/v1/origins/g1-m20/` (no path under the home `~/.cache` appears; `partitions.json` covers repository partitions only), the `cas` section of `fleet status` (that is the hub's store, not m20's), and `fleet mesh call ... listing` (lists paths of the shared tree only). Stopped looking. It needs either a test run on m20 once it has headroom (`disk-census.test.ts` in this folder) or a census with deeper rows.

## Correction: g1-m20 is not retrying `native`

`attempts 3045, exit 1` in m20's `ready.json` is the stored last failure, republished while the stage is held (`native`, reason `grant`, in `✋️holds/🔣️holds.json`). `ready-timings.json` shows the last real `native` run ended about 17 hours before 00:45 (its cause: the live tree could not be promoted and no compatible green generation existed). My earlier statement that the loop was running and might explain the 3 GiB swings was wrong. The swings and the fall below the floor are **unexplained**.

Failed stages retry after 30 s doubling to 20 minutes, with no maximum attempt count. Found no collector for `.cache/f/closure-content/*.json` (hub: 3,224 files, 3.74 GB, about 43 MB/h on Dec 22); too slow to explain GiB per hour, but it grows without bound. Follow-up.

## Content-store collect diagnostics (staged, not landed)

Stage `~/.local/share/semio/disk-stage/content-store` (details in `staged-unit-cache-and-fsmonitor-2026-12-22.md`): the class now reports kept bytes per protection class and fails on a locked store instead of answering 0. New test 0/3 live, 3/3 staged; fleet-collect 36/36, disk-recovery 34/34, CAS 76/78 (the same 2 fail live). No typecheck. Shares files with the `overlays` and `unit-cache` stages: rebase, do not copy, after either lands.

Read from the code, not fixed: on a 245 GB disk the partition only asks for space above 94.7% used, `needBytes` from fleet-collect is ignored, and the recovery path does not pass the store size, so the cap never shrinks to protect the free-space floor. Passing it would delete more cache entries. The collector also always uses `~/.cache/semio/cas`, ignoring `SEMIO_CAS_ROOT`. Whether this explains the 0 bytes on m20, m07 and m16 is unconfirmed: their stores were not inspected.

## Update 2026-12-23 01:33: hub

- Hub free: 36.5 (01:02, coordinator), 35.7, 45.0 GiB at ~01:33 (the jump was not caused by this session).
- Growing: `~/.cache/semio/cas`, 35.3e9 bytes at ~00:42 to 46.5e9 bytes, effective cap 64.4e9; pin `remote-cache-live` holds 19.8e9. No `repo cache gc --reclaim` running; recent runs are `--idle`.
- Removed this session's scratch mirrors (`cs`, `csbase`, `overlays-stage`, `overlays-orig`): no measurable space (APFS clones).
- Stage overlay `~/.l/3f08/st-agent-5c0c30` **not released**: no command found (`repo cache gc --area=stage-overlays` answers "Unknown cache area"; `releaseSessionStagesV1` is not exposed and matches every `st-agent-*` stage). Its five staged files are identical to `disk-stage/unit-cache`.

## Hourly free space (GiB)

| time | hub | g1-m20 |
|---|---|---|
| 12-23 01:44 | 44.3 | 12.5 |
| 12-23 02:44 | 41.2 | 12.4 |
| 12-23 03:44 | 54.9 | 15.9 |
| 12-23 04:44 | 42.8 | 12.6 |
| 12-23 05:44 | 47.9 | 20.8 |
| 12-23 06:44 | 40.4 | 28.5 |
| 12-23 07:44 | 42.1 | 35.0 |
| 12-23 08:44 | 36.6 | 35.4 |

## Hourly free space, hub and lowest serving worker (day shift)

| time | hub GiB | lowest serving worker (GB) |
|---|---|---|
| 12-23 09:27 | 44.8 | g1-m07 13.1 |

## 2026-12-23 09:30: stages prepared for landing

- Bases of `unit-cache`, `overlays`, `fsmonitor-tests` and `content-store` match the live files at 09:28.
- `unit-cache`: `repo land check` passed all gates (nothing applied): tests 12/0 and 36/0, typecheck passed. The 13 type errors noted earlier exist on the live tree too and are not caused by the stage.
- Land order: `unit-cache`, then `overlays` and `fsmonitor-tests`, then `content-store`. `unit-cache`, `overlays` and `content-store` share files, so each later one needs `repo land --rebase`.
| 12-23 10:27 | 37.5 | g1-m07 17.4 |

## 2026-12-23: land checks

| stage | `repo land check` on live | note |
|---|---|---|
| `unit-cache` | passed | queued for the cache-hit session to land |
| `overlays` | passed, 19 files | queued |
| `fsmonitor-tests` | tests gate FAILED | one test: `📥️invocation/🧪️tests` "a declared birth runs a bare file under exactly its declared capabilities…". A control stage that only adds a blank line to the same preload file fails with the same test and the same verdict, so the stage's change does not cause it. The gate calls it green on the live tree but it fails inside the land overlay. |

`content-store` check stopped before its result, on the coordinator's instruction (no more `repo land check` on the hub: type checks need about 10 GB and overlapping ones pushed it into danger at 10:25 and 10:32). Its landing runs the same gates. It is therefore **not** verified against the current live tree by this session. Gate problem filed as blocker g1-server-1346; `fsmonitor-tests` is on hold.

## Hourly free space, hub and lowest serving worker (day shift)

| time | hub GiB | lowest serving worker (GB) |
|---|---|---|
| 12-23 10:57 | 34.2 | g1-m02 14.5 |
| 12-23 11:57 | 39.3 | g1-m14 12.8 |

## Hub `repo cache gc`, real run (2026-12-23, started about 11:19 local)

- Free space: 35.86 GiB before, 36.27 GiB after (+0.41 GiB). A later reading was 35.40 GiB while warm Rust builds ran.
- The run ended with **exit code 1**. The dry run had listed 19.7 GiB (61449 entries) as removable; the real run did not free that.
- The content-store collection was refused: another collector (process 56003) held the lock. That process had ended afterwards. I did not rerun.
- The hub's background collector is working on that store: `~/.cache/semio/cas/v1/guard-collections.jsonl` records runs freeing 5.5, 5.6 and 4.9 GB, about 5 minutes apart, holding the store near 56.6 GB under a 62.8 GB cap.
- Freed by the run itself: 578 MiB stale Rust unit hashes, 154 MiB by sharing identical files (100 files failed), 4.25 MiB logs, 920 KiB land overlays. `compile-cache-rust`, `nx-tmp` and `rust-tmp` were kept because cargo builds were running.
- Also reported: 33 `EACCES` errors unlinking read-only files left in `.cache/scratch` (1.1 MiB in total, so no space concern). The scratch cleanup does not remove read-only trees; follow-up, not fixed.
- Overlays `st-*` in `~/.l/3f08`: none belongs to landfix, overlaypin, serving-fix, held-pass or sidecar-lease. The release function takes a whole lane label and is not exposed as a command, so none was released. Their physical size is not measured.
| 12-23 12:57 | 38.3 | g1-m17 14.8 |
| 12-23 13:57 | 34.6 | g1-m07 10.8 |
