# Why the Rust image did not grow (2026-12-14)

## Live facts (measured before the fix)

- Home image `.cache/b/r/fixed.dmg`: `filesystemBytes` 33,788,264,448 (31.47 GiB), capacity with envelope 33,789,353,984. Mounted at `.cache/b/r/m`, 94-95 % full, 1.9-2.1 GiB free. Host volume `/System/Volumes/Data`: 228 GiB, 27 GiB free.
- `shards.jsonl`: one shard, `d`, born at 16 GiB (`s/d`). All other lanes were in the home image: `p96604` 13.8 GB (9.3 GB of it incremental), `p6a1c3` 5.2 GB.
- `m/u/lane.peaks` records what crate sets really reach: 31-49 GB for the large ones (for example `3f08bbea4d32/*` 36.7 GB, `.../3328ae0e0530` 41.4 GB). The declared need of the lane root is 8 GiB.
- Nobody was draining or stretching: the only caller of `repo cache gc --image-drain` was a hand-run loop in the ticket `CLEAR-WORKFLEET-BLOCKERS/rust-image-drain-loop.sh`.

## Answers to the four questions

1. Growth only at open/creation time? Partly. A shard is stretched only inside `ensureLaneImageV1` (lane acquisition) or after an ENOSPC through `recoverStorage`. The home image is stretched only by `driveImageDrainV1`, and that was never scheduled (the idle collector `repo cache gc --idle` ran collect, retire and reclaim, but no growth step). So nothing ever evaluated the home image while it filled.
2. Does the declared maximum cap it? Yes, in three places, all measured against this host:
   - `nativeImageGrowthPlanV1` (`🪜️growth/🟦️.ts`): the cap of an image that already holds the platform cap was `min(host growth ceiling, volume share of imageMaximum, ...)`. The volume share is 12 % of 228 GiB = 27.4 GiB, below the 31.47 GiB the image holds, so the plan answered `at-cap` for ever. The share bounds what a new image is born with; it must not bound the growth of an image that is already larger (an unfinished edit from 2026-12-09 had added the host-growth branch but left that term in, and its Python oracle, corpus and Rust twin were never updated: the growth test was already failing before this change, 28 rows differed).
   - `growElasticImageInPlaceV1` (pass storage recovery, `🧰️maintenance/🟦️.ts`) refused with `maximum-image-size` whenever the target passed `elastic.rust.maximumBytes` (32 GiB), 0.5 GiB above the image.
   - `homeLanes` admission (`🏊️pool/🟦️.ts`) planned with the declared 8 GiB need and the lane size without its incremental sessions, ignoring the measured peaks (see 4).
3. Wrong thresholds? The 85 % grow threshold and the 16 GiB `wantBelowFreeBytes` of the drain are fine. What was wrong is the demand estimate used by the home-lane planner: a running lane was assumed to write at most 8 GiB although its crate set is recorded at 31-49 GB, and its incremental sessions (9.3 of 13.8 GB for `p96604`) were not counted at all. So the pool kept putting lanes into the home image while it had 10+ GiB spare, and they filled it.
4. Detach never happening while busy? That is the platform rule (macOS cannot stretch an attached image; measured 2026-11-27), so a busy home image cannot be stretched in place. The design answer is the drain (spill new lanes to shards, stretch when nothing runs) plus shards, which only works if (a) something runs the drain and (b) lanes with big peaks are sent to shards instead of the home image. Both were missing.

## Fix

TypeScript, Python oracle and Rust twin kept in parity:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts`: `nativeImageGrowthPlanV1` no longer clamps growth by the volume share; an image holding at least the volume-lowered platform cap follows demand by the host growth share (50 % of host free, 8-32 GiB) up to the declared maximum and the 128 GiB host ceiling, still within the host floor, keep and commitment budget. New pure `nativeImageGrowthCeilingBytesV1` gives the ceiling for the gates.
- `🪜️growth/🦀️.rs`: same cap logic (`platform_cap_bytes`, `host_growth_cap`).
- `🪜️growth/🧪️tests/🐍️.py`: oracle rewritten from the schema numbers (host growth, hostFloor max 32 GiB, per-row `rule` override); `📄️answers.json` regenerated from it.
- `⌨️maintenance/🟦️.ts` (`growElasticImageInPlaceV1`): the `maximum-image-size` refusal now uses `max(policy maximum, nativeImageGrowthCeilingBytesV1(...))`.
- `🏊️pool/🏠️home-lanes/🟦️.ts` new `homeLanesOfV1` and `homeNeedBytesV1`; `🏊️pool/🟦️.ts` uses them: lanes count with their whole size, a running build counts up to its recorded peak, the next lane needs the measured need. A crate set known to reach 34 GiB now goes to a shard when the home image has 20 GiB free.
- `🧹️cache-gc/🛌️idle/🟦️.ts` and `⌨️command/🟦️.ts`: the idle collector (`repo cache gc --idle`, the background loop) now ends with `growImages`, which runs `driveImageDrainV1` (spill, wait for the compilers, stretch through the elastic grow, attach again). Errors are reported, never fatal.

## Tests

`repo test-file` :

- `🪜️growth/🧪️tests/🟦️.ts`: 14 pass. New: 8 corpus rows (live image 31 GiB on a 228 GiB volume grows to 35 GiB with 27 GiB host free, waits when held, refused below the host floor, born cap 27 GiB for a 20 GiB image, continues by host share at 27 GiB, 40 GiB and 120 GiB rows) checked against the independent Python oracle; ceiling test. Before the change this file failed (1 fail).
- `🪜️growth/🧪️tests/aligned-cap.test.ts`: 1 pass (uses an SQLite oracle).
- `🏠️home-lanes/🧪️tests/🟦️.ts`: 3 pass, new live-peak case against the Python oracle.
- `🛌️idle/🧪️tests/🟦️.ts`: 9 pass (oracle gains the `grow` step), `🚰️drain/🧪️tests/🟦️.ts`: 4 pass, pool `💾️disk-admission` 2 pass, `🏊️pool-model` 6 pass.
- Rust `🧪️tests/🦀️.rs` of the growth crate: not run (see "Not verified").

## Applied live?

No, deliberately. When I went to apply it the image had already changed under me: another run had removed lane `p96604` and the shard `d`, the image was at 42 % (18 GiB free) and a new shard `sealed` had just been born. The image was held (a bun process running from `u/sealed` for 7 h, another opening files on the mount), so detaching it would have broken a live run, and with 18 GiB free the drain correctly wants nothing (`wantBelowFreeBytes` is 16 GiB). No hdiutil command was run by hand. With the fix, the next idle collection stretches the home image through `growElasticImageToV1` only when it is below 16 GiB free and no compiler runs under it; on this host the plan gives +4 GiB (27 GiB host free minus the 22.8 GiB host floor), after which lanes spill to shards.

## Not verified / follow-ups

- Rust twin (`🪜️growth/🦀️.rs` and its test) is edited but NOT compiled: `repo test-rust semio_framework_native_image_shard_growth::oracle::the_growth_plan_equals_the_python_oracle_on_every_case` stopped with "tool-query got no machine capacity within 300 s" (host busy). Run it once the host is free; it compares against the regenerated `📄️answers.json`.
- `repo typecheck` of the touched TypeScript files was cancelled by its 900 s bound on the loaded host; the bun test runs loaded every edited module without error.
- Logs of the runs were deleted from `🗑️generated/`; the counts above are from them.
- The host floor is 10 % of the volume (22.8 GiB here). On a host with 27 GiB free the home image can only gain about 4 GiB; the real relief comes from lanes living in shards (their growth now also follows host room beyond the cap). Lanes already in the home image stay there until retired.
- Shard birth is still sized from the measured need capped at the born cap (27 GiB here); a crate set peaking at 41 GB must be stretched after it fills, which the recovery path (`recoverStorage`) now allows beyond the cap.
