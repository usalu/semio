# Lane shard commitment refusal (Dec 8, 06:05, `cutk-1.log`)

## Cause

1. Confirmed. `ensureLaneImageV1` asks `ensureNativeImageShardV1` for a birth. `nativeImageShardCapacityV1` refuses `commitment` when the host-wide room under the commitment ceiling (`laneImageHostRoomBytesV1`) is below a birth. Every idle lane shard still costs `min(capacity, allocated + 4 GiB growth reserve)` in `nativeImageCommitmentSumV1`. Nothing retired or shrank idle shards first, so six dead sessions' images (16-17 GiB declared each, mostly empty) refused the live lane. The per-root budget already credited idle slack (`laneIdleSlackBytesV1`); the host-wide commitment did not.
2. Partly confirmed. In `cutk-1.log` the refused lane `q05f4a6` built at `.cache/b/r/m/u/l/q05f4a6` (`CARGO_BUILD_BUILD_DIR`, `CARGO_TARGET_DIR`), on the shared Rust image with 53 GiB free. The log does not show a build target on `.cache/b/l/m`. Whether some write target resolved to the 62 MB `l/m` mount could not be reproduced. The part that is certain: `admitPassStorageV1` reported only "N MiB remain" and never said which mount produced the number, so a tiny mount anywhere in the write set looked like a general shortage. That hiding is what the second fix removes.
3. A refused lane image already leaves the lane in the home (shared Rust) image; `ensureLaneImageV1` never fails because of its image. This is now pinned by a test.

## Changes

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`
  - `reclaimIdleLaneImageCommitmentV1`: while the commitment room is below a birth, retire idle lane shards whole (unretained lanes first, least recently used first). It skips claimed or live lanes, lanes a process holds (`holders`), and reserved lanes. It re-measures the room after each retirement, so only as many go as needed. Retiring was chosen over shrinking: an idle image costs the 4 GiB reserve however little it holds, and a shrink only lowers that to the 1 GiB minimum.
  - `ensureLaneImageV1`: on `refused: commitment` it reclaims, then decides again once. A final refusal now has the detail `commitment: held by <id> <GiB>, ...` (`laneImageCommitmentDetailV1`), which the existing `[lane] image of lane ...: refused (...)` line prints.
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts` and its schema `🧬️schema/🔣️.json`
  - `measureWriteMountsV1` returns the mount's `path`; the refusal text gains a bilingual suffix naming the tightest write mount and its free MiB (`limit` port; empty when unknown).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`: `writeLimit` feeds that port.

## Tests

- `.../🏊️pool/🧩️image/🧪️tests/🟦️.ts`: idle-shard reclaim (retires exactly one idle shard, never the claimed one, then births), and the refused-lane fallback (all shards held, so nothing is retired, the detail names the holders, no create call, no mount or ledger entry for the lane).
- `.../💾️storage-gate/🧪️tests/🟦️.ts`: refusal names the limiting mount in en and de; `measureWriteMountsV1` expectation updated for `path`.
