# 🫷️ Simulation: one hour of the hub with the room kept free (28 December, stage `hub-keeps-more-free-r2-stage`)

## What is assumed

- Start, from the census of the evening: store 46.7 GiB, free 38.6 GiB, disk 926.35 GiB; pinned by the cache server 38.8, held 2.2, leased 2.1, young 3.4 GiB; no other pins, nothing linked.
- Constant net inflow (19 or 5 MB/s). Nothing else writes to the disk, so store plus free stays the same.
- One pass takes 214 s (the measured median from "locked" to "collected" on 27 December).
- The live graph needs about 38.8 GiB. This is inferred, not measured.
- Held, leased and young bytes stay constant; new entries are pinned by the server until its bound lets them go.
- Cap, server bound, pressure, aim, floor and back-off are the functions of the stage; the passes and the disk are a model, nothing ran against a real store.

## Live, r1, r2

passes / busy minutes / highest store / lowest free disk (GiB)

| Inflow | live | r1 (keep free only) | r2 (with back-off and floor, 4 GiB) |
|---|---|---|---|
| 19 MB/s | 8 / 28.7 / 52.1 / 33.2 | 10 / 35.8 / 46.7 / 38.6 | 9 / 29.7 / 47.9 / 37.4 |
| 5 MB/s | 2 / 7.2 / 52.0 / 33.3 | 4 / 14.3 / 46.7 / 38.6 | 5 / 17.9 / 46.7 / 38.6 |

## r2 by the growth that ends the back-off early (`sliceBackoffGrowthBytes`)

The server bound computed by the stage is 31.7 GiB (48 - held 2.2 - leased 2.1 - headroom 25 % = 12). The main session measured 33.4 GiB with its run of the code; the difference is not explained, so both are shown.

| Inflow, server bound | 2 GiB | 4 GiB (chosen) | none |
|---|---|---|---|
| 19 MB/s, 31.7 | 11 / 36.8 / 46.7 / 38.6 | 9 / 29.7 / 47.9 / 37.4 | 7 / 22.5 / 52.1 / 33.2 |
| 19 MB/s, 33.4 | 11 / 36.8 / 46.7 / 38.6 | 9 / 29.7 / 48.3 / 37.0 | 7 / 22.5 / 52.9 / 32.4 |
| 5 MB/s, 31.7 | 5 / 17.9 / 46.7 / 38.6 | 5 / 17.9 / 46.7 / 38.6 | 5 / 17.9 / 46.7 / 38.6 |
| 5 MB/s, 33.4 | 6 / 21.5 / 46.7 / 38.6 | 6 / 21.5 / 46.7 / 38.6 | 6 / 21.5 / 46.7 / 38.6 |

For comparison, r1 with a server that keeps 33.4: 15 passes, 53.8 busy minutes at 19 MB/s (nearly without pause).

## What it says

- With 4 GiB the busy time at 19 MB/s is about that of live, and the disk keeps 37.4 GiB free at the low point instead of 33.2.
- At 5 MB/s the back-off and the growth amount change nothing; r2 has one short pass more than r1, because a pass planned only for what can go leaves the inflow of its own duration.
- Writes were refused in none of the runs.

## Tests of the stage: the 12 that are red on live too

Run in a scratch copy, 65 files, stage 366 passed and 12 failed, live 355 and 16. No test is red only with the stage. Paths below `🏗️build/`.

| Test file | Test |
|---|---|
| `🌐️remote-cache/📐️blob-bound/🛡️graph-class/🧪️tests/🟦️.ts` | a lookup refreshes a head: with room for one head the most recently used one stays protected |
| same | an evicted graph entry is journalled with its reason, class and clocks |
| `🌐️remote-cache/🖥️server/🧪️tests/⏱️lag/🟦️.ts` | (unnamed failure of the file) |
| `🌐️remote-cache/🖥️server/🧪️tests/🌊️volume-relief/🟦️.ts` | the fleet cache sidecar binds the volume relief of its machine to the server |
| `🌐️remote-cache/🖥️server/🧪️tests/📊️status-contract.test.ts` | authenticated status distinguishes a constrained backing disk from a full image |
| `🌐️remote-cache/🖥️server/🧪️tests/🟦️.ts` | real action results travel the protocol in Bazel's order |
| `🗄️cas/📋️status/🧪️tests/🟦️.ts` | small-volume |
| same | host-store |
| same | equal-age |
| `🗄️cas/📌️pins/🧪️tests/🚧️bounded/🟦️.ts` | a pin written with a byte bound keeps the oldest prefix that fits |
| `🗄️cas/📌️pins/🧪️tests/🟦️.ts` | a pin names its holder by pid and creation time |
| `🗄️cas/📒️ledger/🧪️tests/🤫️idle-compact.test.ts` | an idle compaction leaves the base segment untouched so it emits no file-system event |

Not run: `🚢️fleet-status/🧪️tests` (banned list), type check, Cargo check.
