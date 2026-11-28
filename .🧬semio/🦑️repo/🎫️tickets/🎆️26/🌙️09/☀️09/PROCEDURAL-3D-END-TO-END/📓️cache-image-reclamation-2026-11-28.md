# Cache image reclamation: freed cache space becomes host space (2026-11-28)

## Root cause

- Host: 228 GiB, 19-21 GiB free. `.cache/b` holds about 120 GB of backing files (physical), not 161 GB.
- `.cache/b/r/fixed.dmg` (rust home image) is declared 96 GiB, holds 12 GiB inside and 47 GB physical. macOS unmaps freed blocks only for containers up to 2^35 bytes (32 GiB), so its 35 GB of slack can never return, whatever `repo cache gc --reclaim` frees inside. `.cache/b/d` (36 GiB) is oversize the same way. The lane shard `r/s/pca5c98` is within the cap but 31 of 32 GiB used (honest data).
- The layout invariant already existed: oversize images are "retired whole and born again within the cap" (`repositoryPartitionOversizeV1`, `retireOversizeImagesV1`, `repo cache gc` dry run says "Would retire the oversize image rust whole"). But the retirement only takes the exclusive image lease with ONE NON-WAITING try. A running build holds the image shared, so the try ends `held` ("kept, retires at the next quiescent moment"). Under continuous concurrent builds that moment never comes; the slack is never returned, gc frees space only inside the image (19 -> 21 GiB), and concurrent compiles grow the images again until ENOSPC.
- The earlier fix (machine budget, 2026-11-27) made gc act earlier against the host reserve, but a gc below the reserve still could not turn an oversize image's slack into host bytes.

## Design

Kept the existing sharding (every image within 32 GiB, `r/s/*`), the online kick for images within the cap and the whole retirement for oversize ones; added the missing piece, a drain:

- `nativeImageRotationV1` (pure): `keep` | `kick` (within the cap, unmap online) | `rotate` (above the cap, retire at the first quiescent moment) | `drain` (above the cap AND host free below the host reserve: retire now). Slack floor = max(1 GiB, 10 % of the host allocation).
- A drain is a queued exclusive turn (`acquireQueuedResourceLease`, bound 10 min) on `native-fixed-image:<dir>` for the shard dismantle and the regrow precheck. The fairness policy already gives that prefix an unbounded writer preference, so running commands finish and later commands of other processes queue behind it instead of failing; descendants of a holder are never blocked (no deadlock). After the bound it ends `held` like before, and gc says that evicting inside the image frees no host space.
- `nativeImageRotationSplitV1` (pure): fewest aligned images within the cap for a wanted capacity (shard sizing law).
- gc computes the reserve (`machineHostReserveV1`) and passes the drain bound only while the host is below it, so the escalation happens before ENOSPC, not after. Dry run reports it.
- Admission: the existing disk-recovery gate (`recoverNeedV1`, need + cushion/reserve, image-slack collectors) is unchanged; it still retires with one non-waiting try. Not wired to drain on purpose: a gate runs inside a waiting command whose own tree may hold the image.
- Rejected: hole-punching the dmg from outside (needs the guest free-block map, unsafe online), `hdiutil compact` (UDRW/sparse images only, not unmappable above the cap), sparse bundles (new format, no unmap benefit proven here).

Known limits: a drain retires the home image and dismantles the lane shards (they are recomputable caches, so the next build rebuilds them); the gap between dismantle and regrow is covered by the queued turn of regrow, a build that sneaks in is retried by the next gc.

## Files changed

- new `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/` (`🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/{🟦️.ts,🐍️.py,🔣️.json}`) and its public entry `📦️packages/🟦️typescript/📦️artifacts/.../🍎️image/🔄️rotation/🟦️.ts`
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts`: `repositoryPartitionRotationV1`, `repositoryPartitionDrainMillisecondsV1`
- `.../📦️budget/📥️opening/♻️reset/🟦️.ts`: `dismantleRepositoryPartitionShardsIfQuiescentV1(..., waitMilliseconds)`, `regrowElasticImageOutcomeV1(..., drainMilliseconds)`
- `🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`: reserve, drain bound, dry-run and kept messages (en/de)

## Laws (rotation tests, 12)

Corpus + independent Python oracle (`🐍️.py`, 14 hand-checked + 60 seeded verdicts, 38 splits); this host's case drains; within the cap never rotates; unmeasured or unsupported platform keeps; monotone in slack; slack floor; split is minimal, aligned, within cap and covers the want; waiting drain closes the queue to other processes and never to a holder's descendants; real lease integration: a drain waits for the holder and gets its turn on release. Two hand-written expectations were wrong (percentage floor) and were corrected against the oracle.

## Test results

Via `repo test-file`: rotation 12/12, cache-gc idle 6/6, cache-gc 24/24, storage-budget 25/25, cache-reset 13/13, regrow 2/2, typecheck of the new test passes. `🧩️shard/🧪️tests` 29/30: one real-image test failed on a 16 KiB allocation difference between two measurements while other agents write to the host (flaky by nature, no shard code changed). Typecheck of the 4 edited sources reported only the test typing error (fixed).

## Host free space

Before 19-21 GiB (`df /`), after 19 GiB: not applied. `repo leases status` shows shared holders on r, d, g, n, o, t (a running cargo test and nx graph, 1000+ s old). Applying needs a drain, which would stall every other build for up to 10 min and discard the 31 GiB lane cache, so it was not done on a live fleet. Expected gain once run (`repo cache gc` with the host below its reserve, or at the first quiet moment): about 35 GB from `r` (47 -> about 12 GB physical) and about 10 GB from `d`, i.e. free space 19 -> about 55-60 GiB.
