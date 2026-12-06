# React Flow Lane Headroom Audit

## Current identity and facts

The active compiler lane is `.cache/b/r/m/u/l/p69b0af`: its `lane.json` identifies `semio-hub-flow-component`, session `a3fba9d52db0.a1us84xfgun`, workspace key `3f08bbea4d32` and crate key `fdfdbe7f7ff8`. The root shard ledger `.cache/b/r/shards.jsonl` has a born event for `p69b0af`, path `u/l/p69b0af`, capacity 17179869184 bytes at 2026-12-05 01:51:43.357 UTC; no later event for it. A bounded statvfs sample read 2364866560 bytes available on this mounted lane, versus about 21983301632 bytes available on the backing host. The sampled log repeatedly says the lane prototype is held by running compilers. `lane.size` records a 31322443688-byte older measured peak and should not be mistaken for current capacity or current usage.

## Growth and recovery

The owning `nativeImageGrowthModeV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts:10-33` supports online growth on Linux, but macOS only detached growth. `growNativeImageShardPlannedV1` (lines 61-79) enforces plan, budget/host reserve and serialization, checks an exclusive nonwaiting lease and actual holders when supplied, treats busy as wait, and logs growth only after resize. `ensureLaneImageV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts:35-70`) applies this at lane acquisition. A held macOS lane has no supported online resize. Do not detach, force-resize, remove active files, or attempt to transfer the active build to another image. Host free alone does not enlarge the existing 16 GiB filesystem.

The `reportLaneFullV1` path in `.../🗃️unit-cache/🚪️launch/🟦️.ts:216-250` records a future affinity peak after exhausted full retries; it describes a possible growth on a later unheld acquisition, not an in-flight expansion. Existing automatic ENOSPC collection/retry is not a guarantee of success if the only useful bytes belong to the held lane. The active collector logs already attest held compiler units stay protected. `.../🧹️gc/🗑️temporaries/🟦️.ts:87-105` has separate per-file holder/age protection, so eligible old compiler temporaries can be removed only if its own checks permit; GC of unrelated lanes or host storage does not create free blocks inside p69b0af.

## Watermark meaning and observation

The real disk-watermark image provider `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts:44-68` lists each mounted shard separately as `rust/p69b0af`; it gets that shard’s own `statfs` available bytes via `measureNativeImageShardFreeV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts:235-237`). This value is host-clamped, not the home image or physical host free alone. `decideDiskImagesV1` (`.../🧹️disk-watermark/🟦️.ts:123-155`) classifies each shard; automatic grow applies only to configured unpartitioned home IDs, while a pressured shard requests its partition GC. The 768 MiB hard watermark is a pressure/admission signal, not proof the already-running process will be stopped before ENOSPC. The default heavy admission image selector is `rust`, not the specific lane (`.../🧹️disk-watermark/🟦️.ts:205-216`), so one must not assume a `rust/p69b0af` hard crossing alone gates every subsequent command.

A safe lightweight repeat measurement uses:

```sh
SEMIO_LANGUAGE=en repo tools exec --light python -- -c 'import os; p=".cache/b/r/m/u/l/p69b0af"; s=os.statvfs(p); print(s.f_bavail*s.f_frsize, s.f_blocks*s.f_frsize)'
```

This makes no writes in the lane. `SEMIO_LANGUAGE=en repo cache status` is the documented non-deep ledger/status view. Watch the real lane free, Cargo/link growth and existing collector progress. At the observed 2.20 GiB available only about 1.45 GiB remains above the 768 MiB watermark, but crossing it is not itself a safe stopping or sizing forecast. Wait for already-managed collector/compile; if full recovery becomes necessary, let the real managed ENOSPC retry/typed failure and lane release run, then let the next acquisition evaluate the recorded need and host/budget rules. This audit did not mutate, resize, run a collector or touch either launch.
