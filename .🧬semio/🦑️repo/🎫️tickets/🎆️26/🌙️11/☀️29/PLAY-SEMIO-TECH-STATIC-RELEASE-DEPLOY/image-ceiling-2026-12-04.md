# Image ceiling (32 GiB) audit, 2026-12-04

## Finding

The clean fix is already in the tree (authored in earlier sessions of this ticket); this pass verified it and changed no code.

- Ceiling: `imageCap` const `maximumImageBytes = 32 GiB` in `budget/🧬️schema/🔣️.json`; the schema refuses any policy declaring a larger image.
- Sizing (`budget/🔣️policy.json`): `elastic.*.maximumBytes` <= 32 GiB; dependencies fixed at 32 GiB; the rust partition (96 GiB nominal) is sharded (`imageShards`, roots `u/l`, `u`, `""`), each shard born within the cap (`nativeImageShardCapacityV1`, `nativeImageRotationSplitV1`).
- Lifecycle: `nativeImageRotationV1` yields `kick` within the cap and `rotate` (quiescent) or `drain` (host below reserve) above it; `repositoryPartitionOversizeV1` reads the image receipt and `cache-gc/⌨️command` consumes it. Linux/Windows have cap 0 or no images, so they are unaffected.
- The live `r` (96 GiB) and `d` (36 GiB) images are oversize by receipt, so the tooling retires and re-births them within the cap at the next quiescent moment. Nothing was detached, resized or deleted here.

## Tests

- `budget/🧩️images/🧪️tests/🟦️.ts` (JSON fixture + Python model) and `budget/🧪️tests/🧩️shards/🟦️.ts` (invariants, oversize receipts) were queued with `repo test-file`, waiting for exclusive access behind the running Play build.


## Test results (final)

- `budget/🧩️images/🧪️tests/🟦️.ts`: 6 pass, 0 fail.
- `budget/🧪️tests/🧩️shards/🟦️.ts`: 7 pass, 0 fail.
