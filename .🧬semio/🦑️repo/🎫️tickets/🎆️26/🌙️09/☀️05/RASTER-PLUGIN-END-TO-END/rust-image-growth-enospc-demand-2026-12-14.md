# Disk-full demand drives the idle growth of the Rust image (2026-12-14)

## Cause

- A lane that failed as disk full recorded nothing about its demand when it lived in the home image: `reportLaneFullV1` returned before recording for a lane without a shard, and the Rust launcher (`🪝️hooks/🦀️.rs`) never recorded a demand at all. The Rust pool did not write `lane.peaks` either (only the TypeScript `recordLaneSizeV1` did).
- Where a peak was recorded, it was the observed one. A run cut short by ENOSPC only reaches a lower bound of what it needs.
- The idle growth step (`driveImageDrainV1`) asked only "free < 16 GiB and the host plan grows". After `repo cache gc --idle` freed the image to 19 GiB free, that was false, and the step said "no stretch needed", although the last workload needed more than the whole image. The next run filled it again.

## Fix

1. Recording (TS and Rust twins, one shared corpus):
   - `laneDemandBytesV1` / `lane_demand_bytes`: a disk-full run demands `max(capacity of its image, observed)`, a normal run what it held.
   - TS `reportLaneFullV1` (`🚪️launch/🟦️.ts`) now records it for home lanes too (capacity of the mounted home image) and uses the function for shard lanes.
   - Rust: `record_lane_demand`, `record_lane_peak`, `read_lane_peaks` (`🛤️lanes/🦀️.rs`, writes the same `lane.peaks` the TS pool reads); `record_lane_size` now raises the peak like its TS twin; the launcher hook (`attempt`) calls `record_demand` when the run is still disk full after its retries. A lane on the host volume itself (volume total equal to the partition total) records nothing, the host volume is no capacity the workload could be given.
2. Growth need:
   - `homeNeedBytesV1(declared, measured, demand?)` takes the recorded demand; new `homeDemandBytesV1(peaks)` is the largest recorded demand of a cache root (`🏠️home-lanes/🟦️.ts`).
   - New pure `nativeImageDemandPlanV1` (+ `nativeImageDemandTextV1`) in `🪜️growth/🟦️.ts`, Rust twin `demand_plan` / `demand_text` / `ceiling_bytes`: the growth plan with the demand as its measured need. Need = demand + the rule's headroom (`nativeImageShardWantBytesV1`, 25 % for the real rule). It stays inside the existing host floor, keep, commitment budget, declared maximum and ceiling, because it is the same `nativeImageGrowthPlanV1`.
   - `driveImageDrainV1` (`🧹️cache-gc/🚰️drain/🟦️.ts`) now wants to stretch when the old rule says so OR the demand presses the image (reaches the 85 % grow threshold) and the plan grows; the target is the larger of both. With 19 GiB free after the cleanup and a recorded demand equal to the image, the drain now starts, spills new lanes to shards, waits for the compilers and stretches.
3. Honest shortage: when the reachable size is below the need, the plan carries `short` and a `limit` (`host-floor`, `ceiling`, `budget`, `unsupported`), and the drain line replaces "no stretch needed" (or is appended to the start/wait lines) with e.g. "Image rust: the recorded workload needs 62.0 GiB (31.0 GiB plus headroom), the host can give 35.0 GiB: its free bytes must stay above the host floor. / Image rust: die aufgezeichnete Last braucht 62.0 GiB (31.0 GiB plus Reserve), der Host kann 35.0 GiB geben: ...". Five new bilingual messages in the growth schema (`demandGrows`, `demandShortHostFloor`, `demandShortCeiling`, `demandShortBudget`, `demandShortUnsupported`).

## Tests

- `🪜️growth/🧪️tests/🟦️.ts`: 15 pass (new: 13 demand corpus rows against the independent Python oracle, including lines in en and de; hand-checked rows: full image + 27 GiB host gives 35 of the 62 GiB needed (host-floor), roomy host stretches to 62, held waits, host below its floor refused, 10 GiB demand does not press, declared maximum -> ceiling, budget, unsupported platform).
- `🏠️home-lanes/🧪️tests/🟦️.ts`: 4 pass (new: need follows demand, planner against the oracle).
- `💾️disk-admission/🟦️.ts`: 3 pass (new: 5 demand rows, production + Python oracle).
- Rust `semio-framework-native-image-shard-growth`: 10 pass (new: `the_demand_plan_and_its_lines_equal_the_python_oracle_on_every_case`, `the_ceiling_follows_the_born_cap_...`), reads the regenerated `📄️answers.json`.
- Rust `semio-framework-repo-cargo-lanes pool`: 19 pass, 2 ignored (new: `a_disk_full_lane_demands_at_least_the_capacity_of_its_image`, shared corpus + scratch lane + independent JSON parse).
- Rust launcher hook (`🪝️hooks/🦀️.rs`, part of `semio-framework-repo-cli`): `repo cargo ... check -p semio-framework-repo-cli` passes (compile only, no unit test). That check pushed the image from 10 GiB to 2.9 GiB free (91 %) together with the raster run; watch the image.
- Not unit-tested: `driveImageDrainV1` itself (needs a real mount); its decision is the pure, tested plan.

## Files

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/`: `🟦️.ts`, `🦀️.rs`, `🧬️schema/🔣️.json` (messages, corpus type), `🧪️tests/{🟦️.ts,🦀️.rs,🐍️.py,🔣️.json,📄️answers.json}`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/`: `🧵️lane/🟦️.ts`, `🚪️launch/🟦️.ts`, `🧵️lane/🏊️pool/🏠️home-lanes/{🟦️.ts,🧪️tests/🟦️.ts}`, `🧵️lane/🏊️pool/🧪️tests/💾️disk-admission/{🟦️.ts,🐍️.py,🔣️.json}`
- `🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs` and `🛤️lanes/🧪️tests/🏊️pool/🦀️.rs`
- `🏗️build/🧹️cache-gc/🚰️drain/🟦️.ts`, `🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`

## Reinstall

Yes. The `repo` native binary embeds the Rust lanes crate and the launcher hook (demand recording in Rust-run lanes, `lane.peaks` raised by `record_lane_size`). The TypeScript parts (idle drain growth step, home-lane need, `reportLaneFullV1`) are read at run time by the repo CLI's bun side only if it loads them from source; if the idle collector runs from the installed bundle it needs the reinstall too. Run `repo run repo-mcp:install` (coordinator) after the raster run ends. Until then the existing recorded peaks (`m/u/lane.peaks`, 36-49 GB) already feed the new growth need once the TS side runs; the demand of the failed run 15 itself was never recorded (old binary), so the first stretch follows the old peaks.

## Not done

- `plan_disk_admission` (admission of a second lane) still uses recorded lane sizes, not the demand; wiring `lane.peaks` into `PoolLane` would change its corpus and both pool twins.
- The demand is the largest peak of any crate set in the cache root, not only those living in the home image; the plan clips it at the existing ceilings and floors and reports the shortage.
