# Lane image growth (2026-12-14)

## Root cause
- The refusal came from `admitPassStorageV1` after earlier passes had started. `p0f209f` was an 8 GiB image with 3385 MiB free, 5 MiB short of the 3390 MiB `prototype-24-lean` needed.
- Nothing recovered it, for three reasons:
  1. `growStorage` was never passed to `runNativeBuildDriverV1`, so the gate had no `grow` port ("no image grow is available here").
  2. The existing retry (`laneShortfall` -> `lane.recoverStorage`) only fires while `started===0`. Here it was a later pass.
  3. The gate's grow decision used the 72 GiB host reserve of the main image. That would also have refused a lane image on this host (27 GiB free).
- The lane image grow itself (`ensureLaneImageV1` -> `growNativeImageShardPlannedV1`) was refused with `grow: budget`. The host-wide commitment was 55.8 GB against a 45.1 GB ceiling. A birth retires idle lane images in that case, but a grow of an existing image did not.
- A new image was sized from the percentile of lane sizes, with no reserve above the largest measured lane. `lane.size` (9.3 GB) was recorded after the image was born, which made it larger than the 8 GiB image.

## Changes
- Sizing (TS plus Python oracle, JSON fixtures):
  - `💾️storage/🍎️image/🪜️growth/🟦️.ts`: the preferred size is `max(declared, largest measured + reserveBytes)` with the rule headroom.
  - `🧬️schema/🔣️.json`: `laneSizing.reserveBytes` = 2 GiB, the gate's reserve.
  - `🧪️tests/🐍️.py` and `🧪️tests/📄️answers.json` regenerated.
  - `🧪️tests/🔣️.json`: 2 new lane rows.
  - `🧪️tests/🟦️.ts`: new test, born capacity is at least the largest measurement plus the reserve (hand value: 9.33 GB gives 22 GiB).
- Gate grow port:
  - `component-pass/💾️storage-gate/🟦️.ts`:
    - `StorageGrowPortV1.facts` may carry `hostReserveBytes`.
    - New `laneGrowMinimumFreeBytesV1` (pure) and `laneStorageGrowPortV1`.
    - A failed grow is stated by the gate.
  - `component-pass/🟦️.ts`: admissions are serialised when `growStorage` is present, so no pass is admitted while the image is detached.
  - Pool and lane:
    - `🏊️pool/🟦️.ts`: `PooledLaneV1.storageFacts()` and `LaneStorageFactsV1`.
    - `🧱️component/🟦️.ts`: the lane exposes `storageFacts()`.
    - `driver-stages/🟦️.ts`: passes `growStorage`, built from `lane.storageFacts()` and `lane.recoverStorage`. The grow runs through the same primitive as the lane retry, `ensureLaneImageV1` -> `growNativeImageShardPlannedV1`. For `.cache/b/r/m` the equivalent is `recoverRepositoryRustPassStorageV1`.
  - `🏊️pool/🧩️image/🟦️.ts`: a grow refused for `budget` retires the idle, unheld lane images (`reclaimIdleLaneImageCommitmentV1`) and stretches again.
- Tests:
  - New `storage-gate/🧪️tests/🌱️lane-grow.test.ts` and `🧫️fixtures/lane-grow.json`, checked against SQLite arithmetic.
  - New `🧩️image/🧪️tests/🔣️commitment-growth.json` plus a test in `🧩️image/🧪️tests/🟦️.ts`.
  - Updated expectations in `🧩️image/🧪️tests/🟦️.ts` (16 to 18 GiB, 28 to 32 GiB, host-short case on a separate lane).
- Rust: the lane sizing and lane code have no Rust mirror. I did not add Rust for the gate helper because cargo builds are forbidden and I could not compile it, so it is open.

## Test results
- growth tests: 14 pass, 0 fail.
- `🌱️lane-grow.test.ts`: 3 pass, 0 fail.
- `🧩️image` tests: 27 pass, 0 fail.
- pool-claims and lane-retry: 18 pass, 0 fail.
- Typecheck: `repo typecheck` over the 8 changed source files and 1 test file (73 files with importers) was still running at report time. It is slowed by memory pressure from the launch. The log is `🗑️generated/typecheck-2.log`. Treat it as unverified.
- `storage-gate/🧪️tests/🟦️.ts` cannot load at HEAD. It imports `graphStorageUnitsV1` and `passStorageFootprintsV1`, which no source exports. This predates my work and I did not fix it, so my gate tests are in a separate file.

## p0f209f
- Nothing held it: `lsof +f` was empty and no cargo or rustc process ran.
- I took the lane claim. The first `ensureLaneImageV1` answered `grow: budget`.
- `reclaimIdleLaneImageCommitmentV1` then retired two idle, unheld lane images, `qf3ff80` (os-mcp) and `q7134ea` (plugin-describe). `q1e490a` is still there.
- The second `ensureLaneImageV1` grew the image from 8 GiB to 14 GiB (15032385536 bytes). `df` shows 14 GiB size, 4.7 GiB used, 9.3 GiB free.
- Logs: `🗑️generated/lane-grow-p0f209f-{1,2}.log`. Scripts: `lane-image-grow-p0f209f.ts` and `lane-image-commitment-probe.ts`.
- I did not touch the lane image after that, as the coordinator asked.
