# Running Native Disk Contingency

A read-only `repo cache status` sample reports the mounted Rust image capacity as 25,768,755,200 bytes and used space as 18,143,473,664 bytes, a difference of 7,625,281,536 bytes. This is a changing sample, not a reservation. The ledger reports aggregate image usage and does not identify any additional idle lane or establish its reclaimable bytes.

The normal Cargo image pressure collector `collectRustImageV1`, also used by `repo cache gc`, can collect eligible idle lanes through `collectIdleLanesV1` and `removeIdleLaneV1`. The lane collector explicitly excludes live, restart-held, compiler-active and unresolved-custody lanes; each removal takes and rechecks the lane's own claim. An actual future collection still requires that fresh check: the status sample alone establishes no candidate or guaranteed yield.

`nativeImageGrowthModeV1` and `growNativeImageShardPlannedV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts` specify detached growth on macOS, with a nonwaiting exclusive image lease and holder check; a held or busy image returns wait. No supported online growth of this active mounted image was established. Host free space alone does not satisfy those custody and growth policy conditions.

No reclamation, resize, signal, hold, compilation or production edit was performed.
