# Cache gc repair and lane disk policy, live

## 1. `repo cache gc --reclaim=8G` ends in "Unknown pinned tool: all"

Root cause: the repair after a collection calls `runToolchainsSetupV1(root, invocation, control, setupSelection, [], false)`. Its third selection argument is a list of tool ids, where an empty list means the whole table (the CLI word `all` is turned into `[]` by `repo tools setup all`). The policy `cache-gc/tool-pins/🧬️schema/🔣️.json` authored `setupSelection: ["all"]`, so `selectToolRowsV1(["all"])` looked up a tool row named `all` and threw `Unknown pinned tool: all`. The repair therefore could never succeed and every gc whose registry check failed (here the tectonic verify) exited 1.

Fix: `setupSelection` is now `[]` (the whole table).

Regression test (`cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts`): the policy selection never contains the literal `all` and resolves through `selectToolRowsV1` to exactly the rows of the whole table.

## 2. Lane disk policy: promoted, wired, but incomplete

Findings:

- Promoted: `promotions.jsonl` of the sealed implementation records the lane files (`🛤️lane`, `🌱️incremental-mode`, `🔮️growth`) at 14:08 today, before both ENOSPC failures (runs 20261208T155754488Z-90125-9151po at 17:32 and 20261208T164106269Z-69238-rs3pd6 at 17:50). The unit-cache script snapshot sealed at 17:50 carries the ENOSPC diagnosis.
- Wired: the running `cargo test` processes carry `CARGO_INCREMENTAL=0` and `SEMIO_UNIT_CACHE_LANE*`; every lane's `debug/incremental` is empty now (0 bytes); `withCompilerWorkspaceViewV1` calls `admitLaneGrowthV1` after acquiring the lane. So incremental is off for test lanes. The 16 GiB `incremental` directory stems from lanes that ran before the promotion; admission drops it only when that lane is acquired again.
- Wrong (the real defect): admission judged each lane alone against the free bytes of the image. Three lanes admitted within the same seconds each saw the same free space; `lane.settled` shows crate sets that settle at 8.5, 6.6 and 10.9 GiB, 26 GiB together in a 30 GiB image with a headroom floor, so every one of them was admitted and all grew until ENOSPC. A crate set without recorded evidence is still admitted unpredicted (the first run after promotion had none).

Fix (growth admission queues behind the lanes ahead):

- New `🧹️gc/🔮️growth/🧾️reservations/🟦️.ts`: each admitted lane writes a claim (`lane.growth`: projected size with margin and claim time) before measuring; `outstandingLaneGrowthV1` sums, for every other live lane with an older claim (ties by lane id), the expected size minus what it holds now. Claims of dead lanes count nothing; the claim is released when the compile ends (`recordLaneGrowthV1`) or the admission is refused or cancelled.
- `planLaneGrowthV1` takes `reservedBytes`: shortfall = growth + floor + reserved - (free + dropped incremental).
- `admitLaneGrowthV1`: when short it collects (incremental sets, then idle lanes least recently used), and when lanes ahead still have to grow it queues: prints `laneGrowthWaiting` (EN and DE), polls every `pollMilliseconds`, collects again each round and starts as soon as the space is there, up to `waitMilliseconds` (30 min); abortable through the signal. With nobody ahead and still short it refuses as before (`LaneGrowthRefusedV1`).
- Schema `unit-cache/🧬️schema/🔣️.json`: `growth.reservationFile`, `waitMilliseconds`, `pollMilliseconds`, message `laneGrowthWaiting`, `reservedBytes` in `LaneGrowthVector`.
- Incremental stays off for every subcommand except `run` (unchanged, already covered by `incrementalModeVectors`).

Files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🧬️schema/🔣️.json`
- `…/🏗️build/🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts`
- `…/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts`
- `…/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🧾️reservations/🟦️.ts` (new)
- `…/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json`
- `…/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📈️lane-growth/{🟦️.ts,🐍️.py,🔣️.json}` (15 vectors checked by TypeScript, Python and SQLite; two new tests: claim ordering and the queueing of concurrent lanes including cancellation and refusal)

Tests: see the final section.

## Promotion

`repo-mcp:install` is already running (pids 40738, 43501 at the time of writing, started by another agent); not started a second copy. The lane tooling is read from the sealed snapshot, so the new claim logic reaches `repo cargo` runs only after `SEMIO_REPO_SEAL=promote repo` has promoted the live tree; see the final section for what was done.

## Test results

- `repo test-file` cache-gc tool-pins: 8 pass, 0 fail (new regression test included).
- `repo test-file` unit-cache lane-growth: 8 pass, 0 fail (15 vectors agree across TypeScript, Python, SQLite; claim ordering; concurrent-lane queueing, cancellation, refusal).
- Promotion: `SEMIO_REPO_SEAL=promote repo fleet status` promoted the live tree (new record in promotions.jsonl, exit 0). `repo-mcp:install` was already running (another agent), so it was not started; the lane tooling is read from the sealed snapshot, so no install is needed for it. Not verified end to end: a live three-lane `repo cargo test` under pressure, and `repo cache gc --reclaim=8G` was not re-run (the repair path is covered by the regression test).
- Limit: a crate set with no `lane.settled` evidence is still admitted unpredicted and makes no claim.
