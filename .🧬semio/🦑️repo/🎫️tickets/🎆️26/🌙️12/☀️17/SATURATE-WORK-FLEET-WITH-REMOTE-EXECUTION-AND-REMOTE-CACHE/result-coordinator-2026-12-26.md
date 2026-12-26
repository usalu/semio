# 🧭️ Coordinator, night of 25 to 26 December (state 05:20 CET)

## State at 11:25: first landing live

- **Live since 11:20: `owner-hang-2-stage`** (11 files, rollback `owner-hang-2-stage-20261226T102050-2c56e6`). Checked: 11 of 11 on the hub, 36 of 36 checked paths equal on m07 and m11, nothing held.
  - Cause: 28 `component-pass-*` targets of `@semio-tech/semio-tech-play` take the whole repository as compile input; every module was walked once per target (656,402 visits). Now each module is read once and shared: 26 min measured instead of unfinished after 80. Output identical. `owner-hang-2026-12-26.md`.
  - The project file is unchanged on purpose: `freshness` would drop 52 generated tasks from the plan.
- **Big batch, third run (`common-batch-5a3-stage`, 173 files):** run 1 red on two types, run 2 red on two expectations of a new test. Both ours, both fixed. In its gates since 11:25.
- **Next: `common-batch-6-stage`** (5b, 5c, graph-retired, crates, lost-exports, live-reds; 177 files, 28 deletions), built on 5a2, not gated.
- **Cache outage 08:50 to 09:40:** the bound shrank from 59 to 15 GB because the hub's disk was nearly full. The other session deleted a 23 GB leftover; the cache recovered. Blocker g1-server-1410.
- **Landings start slowly:** 11,600 claim files read twice per path, 29 min for 171 files. Fix (`claims-once`) is in 5a3: 0.2 s instead of 1 to 7 s per read, two reads in total.
- **25 files that existed only on the hub** (since 25 December 09:03) are published, equal on m07 and m11.
- **Norm:** the hub's norm does not compile, now proven by the release build (E0599, four `QuantityKind` variants). `norm-repair-stage-minimal` is being checked, 536 crates without an error. The full repair (more lost work of 17 December) follows later.
- `door-guard.sh` (scratch) ends only the automatic graph refresh while a landing runs; 5a3 makes that unnecessary.

## State at 07:58, still nothing of ours live

- **Baseline:** 41 to 64 of about 165 cores busy, half-hour averages 51 to 59 between 03:30 and 06:30. The landing is measured against this.
- **m18:** daemon restarted 06:43 (five hung graph children, 6.5 GB): room for jobs 280 to about 4000 MB. m21 restarted 07:40 (hung cargo grant), back in 2 minutes; whether that cargo is gone is not verified.
- **m11:** bazel set up 06:54. The next bazel test batch passed 8 of 8; before, none of these files had run.
- **Wide run:** 1080 of 1117 files with a verdict (772 passed, 306 failed). Second pass of the failed ones paused for the 5a checks and the release compile. Triage: `wide-run-triage-2026-12-26.md`.
- **Slow graph (main suspect for the hub's 2.5 h plan and the hung children):** one owner is verified for up to an hour; the other session measured about 125,000 lstat and 118,000 readdir rows per owner. Fix in work: `owner-hang-stage`.
- **m21 withholds `cargo` and `run`:** graph service fails with "Bound retired graph namespace changed". Fix in work: `graph-retired-stage`. See `m21-workspace-2026-12-26.md`.
- **Norm:** the hub's own version very likely does not compile (`PvOperatingMode` used, defined nowhere). The fleet set must not go live unchanged. `norm-repair-stage` compiles on m18.
- **Landing order:** 5a (164 files) -> 5b (73) -> 5c (40: silent test failures, never-ready workers) -> owner-hang, graph-retired, lost-exports, crates.
- Proven on workers for 5a: cargo check `native-build-compiler-resources` (m15) and `capacity-decision` (m21), exit 0; test `resident-lane` (m21), exit 0.
- **For the user, new:** m21 needs `SEMIO_REPO_SELF_REINSTALL=off repo service host stop` at the machine (untested). Sessions work on m02, m15, m16.

## State at 06:25, nothing of ours is live yet

Hub: belongs to the other session's release build since 05:15. No gate, typecheck or cargo of ours runs there until it says it is over. Go-ahead for the norm files is bound to two conditions (below).

**Why most workers do not take jobs**

| Worker | Cause | Fix |
| --- | --- | --- |
| m14, m20 | the `dependencies` stage waits for the held `native` stage | `ready-serves-stage` (must first prove that the user's holds stay effective) |
| m17, m22 | held `native`, no probe ever runs | `ready-serves-stage` |
| m02 (inferred), m11 (shown) | managed bazel missing: 312 "failed" verdicts of tests that never ran | `silent-test-stage`; bazel setup on m11, refused so far for memory |
| m18, m16, m02, m08, m15, m21 | memory; stuck owner-pool children on m18, m02, m16 | `worker-room-stage`, inside 5a |

The fleet's `end-orphans` and `reap` do not help: the children still have a parent.

**Next landing:** `common-batch-5a-stage` (164 files), then `common-batch-5b-stage` (73). Not gated yet; an agent tries the gates on workers.

**Norm:** 883 files prepared in `~/.local/share/semio/norm-head-2026-12-26/` (before, tree, manifest). g1-m11 compiles exactly this content (883 of 883 by sha256). Not purely additive: value changes and unclassified items are under review (`norm-update-review-2026-12-26.md`). Hub list: `hub-behind-fleet-2026-12-26.md`.

**Mistakes of this session since 05:20**

- An orphaned comparison script used up to 29 GB on the hub from 05:36 to 06:06, beside the release build. Ended; the other session was told.
- The test driver lost results whose verdict came only as a table. Fixed; 42 verdicts recovered. 258 worthless ones from m02 and m11 were not kept.

Times are CET. "Stage" folders are under `~/.local/share/semio/`. Nothing of ours has landed yet.

## Live and confirmed

- npm locks of `✏️s`, `♻️mit-bestand`, `🏢️semio-tech` and `🌎️hub` regenerated: only `nest-2d` and `nest-3d` added, frozen install exit 0 with the new locks and 1 with the old ones, `repo preflight` exit 0. They had kept m07, m11, m15 and m21 from offering graph, typecheck, test and run, and had made the hourly graph reads of 19:49 and 20:50 fail.
- The repo CLI compiles on the live tree: `cargo check --configuration=release --bins` on g1-m11, exit 0, run `20261225T204239750Z-18838-qe2nd7`. The native faults shown by workers date from 22 December; their `native` stage is held and cannot retry.
- From the other session: m08 serves again; an in-use probe of the compiler store is fixed; missing gis and trinity sources are restored.

## Causes found

| Symptom | Cause | Fix |
|---|---|---|
| Landed files vanish after about 20 minutes | Race in the change group of `repo land batch`: paths stay held, the publisher skips them silently, the drift audit resets them (46 of 74 files on 25 December; 25 new files exist only on the hub) | `land-publish-stage`, in the batch |
| Hub memory guard kills work | Typechecks book 2 GB, one used 9.4 GB | `typecheck-booking-stage` |
| Hub never refuses remote work for load | The sampled load is capped at 10, the limit is 15 | same stage |
| Cache server at 1.6 cores | Input leases probably sent blob by blob (inferred from request rates) | in the batch |
| Compile health reports far too many broken crates | Disk refusals counted as broken crates, mostly from m01 | in the batch |
| `graph.image-missing` | False alarm: the compiler store lives in `~/.l/3f08/x/p`, doctor looks in `.cache/b/r` | open, native |
| No sealed graph on the hub since 24 December | Automatic reads end after 1 h; a full read needs about 3 h (1624 of 5947 projects after 51 min) | start one on purpose; blocker g1-server-1397 |
| Workers promote again and again | Every live edit in the repo library restarts them | land in batches, no live edits |

## Waiting stages, in this order

1. `common-batch-3-stage` (97 files, TypeScript). All gates green at 00:11, not applied. The next run repeats all gates (about 35 minutes). Command: `repo land ~/.local/share/semio/common-batch-3-stage`. **Agreed with the other session: gates only after its hub plan is through, apply only after its build, and ask first** (cache and scheduler restart).
   After the apply, within 15 minutes: no held `change-group` rows without an open group in `.cache/f/conflicts/events.jsonl`, all files in the hub's journal and on two workers, cache and scheduler replaced and answering, the 25 hub-only files published.
2. `typecheck-booking-stage`: `repo stage typecheck`, then its tests.
3. `missing-target-alarm-stage` (needs batch 3 first): typecheck, fleet status tests, Rust half. At a hub load of 60 to 70 it never gets a turn.
4. `fixtures-return-stage`: four fixtures from g1-m03.
5. `land-hold-stage` (needs batch 3 first): `--hold`, `--await-release`, and `batch --dry-run` that applies nothing. **Until it lands, `repo land batch --dry-run` applies.** Tests never run.
6. `crates-core-stage`, `crates-tests04-stage`, `crates-canvas-stage`, `native-tests-stage`: not proven by a compiler. None of the 15 crates of the core stage is confirmed.
7. `drift-audit-rust-stage`, `stale-ready-native-stage`: Rust, the first for the next native binary.
8. From the other session: `nested-supplement-stage` (review, then try on one worker), `admission-width`.

9. `unit-key-rebased-stage` (23 files, from the other session, `cache-divergence-2026-12-26.md`): rustc's crate hash depends on whether a dependency's source is readable, so workers and checkouts produce different `.rmeta` bytes for one key; 26 of the 64 newest stored refusals. **Own landing after its build and after batch 3: it rebuilds every Rust unit once.** Before that: review its Rust build-library file and run its Rust tests.

Also open:

- Remote operations are cut at 3600 s although `--seconds=14400` was asked (three release passes).
- g1-m02 holds a different `✏️s/…/🧿️semio/…/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` (`d69076b5`, 2421 bytes) than the hub, m11 and m16 (`9dd7b7c8`, 2555 bytes), with an empty queue and publish ground `unsealed`. Save the differing files (`m02-differing-files-2026-12-25.tsv`, `walk-worker-recent-files.py`), then `restart-replica`, once no release pass runs there.

Do not use: `common-batch-1-stage`, `common-batch-2-stage` (contained in 3), `land-verdicts-stage` (dropped).

Open blocker to confirm by a run: g1-server-1400, a gate may load the live copy of a workspace package instead of the staged one.

## State 05:20: next landing, replaces items 1 and 9 above

Two landings were refused by one test each, nothing applied: 04:02 (nx observation, "yields to cancellation") and 05:07 (`common-batch-4-stage`, 131 files, unit-cache "compile slots ... first-in-first-out"); typecheck, Rust and suite-law were green. The agreement stands: the hub belongs to the release build of the other session until it reports the build done.

1. Hub free: run the tests of `steady-tests-stage` (3 files, never run) alone. They replace the two tests above by versions without wall-clock luck.
2. Build batch 5 = `common-batch-4-stage` (batch 3 without nx observation, plus `unit-key-after-batch3-fixed`, `operation-ceiling`, `partial-memo-bound`) + `steady-tests-stage` + `observation-return-stage`. Compare bases with live, ask the other session, `repo land`.
3. After the apply: the checks of item 1 above, then compare one local and one offloaded compile of the same unit (digests must be equal, see `unit-key-review-2026-12-26.md`).
4. Then in one batch: `typecheck-booking`, `missing-target-alarm`, `fixtures-return`, `land-hold` (now with one repeat for a test that is red with the stage and green on live), `crates-*`, `native-tests` after their own checks.

Do not land: `unit-key-rebased-stage` and `unit-key-after-batch3-stage` (defect: local and offloaded compiles would differ).

Why the tests gate ran 27 minutes on the hub: one test file refused by the fleet aborts all remote requests of the gate (blocker g1-server-1404). The typecheck needs 8448 MB, which 16 GB workers rarely have free.

g1-m02: a Claude session works there (`fe20b484`, agent "site", procedural.semio-tech.com). Its work since 24 December never left the machine. Saved in `~/.local/share/semio/m02-before-restart-2026-12-26/`; asked through the fleet mesh (message `e0071d458c06069f`) what may be published, no answer yet. **Do not restart, rebaseline or resync m02:** it holds old versions of at least 22 files.

## For the user

1. macOS permission and the `native` hold in `✋️holds/🔣️holds.json`. There is no proven way back yet.
2. m03, m04, m05, m06, m13 hold unpublished work; sync stays off. m10: sync is off, nobody recorded who did it. m03's cargo `🟦️.ts` must be merged by hand with the hub's.
3. m12: repair on the machine; its daemon ends at start (`exact declared managed workspace generation path required`).
4. m01: `~/.rb` (35.7 GB, growing), m07: `~/.g` (51.4 GB). Not created by the repo. May they go? Both machines are short of disk. m01's roles are switched off by `SEMIO_READY=off`.
5. `native-capacity-stage` (m03's functions, removed on purpose) and `native-lanes-stage` (`host_disk_for_placement`, only tests call it): land or drop?
6. Crates that need their authors: `semio-plugin-job`, `semio-renderer-wgpu-engine-graph`, `-icon-host`, `-program-bridge`, `-scene-canvas2d`, `semio-framework-repo-runtime-adoption`, `-repo-test-runner`, `-repo-workspace-cleanup`.

## Throughput

Samples every minute: `🗑️generated/throughput-2026-12-25.jsonl`. No gain is claimed yet: about 45 of 172 cores at 21:20, 48 to 70 of 120 to 150 around 23:05, 63 of 172 at 00:54 with 11 remote jobs, most of them from the release build of the other session. To be measured after batch 3 with the wide test run (`cache-hits-wide-run-drive.py`, folder `wide-run-b`; it was stopped at 21:23).

## Details

`lock-repair-`, `native-repair-`, `crate-repair-`, `cache-server-load-`, `health-yield-`, `landings-`, `drift-audit-`, `typecheck-booking-`, `missing-target-alarm-2026-12-25.md` and `land-verdicts-2026-12-26.md` in this folder.
