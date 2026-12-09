# Lane Growth Physical Forecast

The previous lane size walker summed each path, counting hard-linked Cargo outputs repeatedly. Both compiler finalization and generic lane scans raised persistent crate-affinity maxima, including incomplete multi-generation work. A 62.1 GiB historic sum therefore demanded 77.7 GiB of growth for the new empty lane despite the earlier independent unique-inode census.

Growth admission now reads only versioned physical-inode forecast receipts, separately from existing GC occupancy records. A receipt is emitted only after a proved clean-start callback completes and remains uncancelled; a returned numeric or process-status result is conservatively excluded. The Hub producer uses `Promise<void>` and `plan.produce()` and thus meets the callback shape when it completes. Every same- or different-affinity sample uses a distinct atomic receipt and readers take the maximum; Python and SQLite remain independent comparison oracles. Inode identity fallback counts each path if the platform does not provide a usable inode. The file-count bound and cancellation checks apply to measurement. No-evidence admission retains existing behavior; actual free-space floor, collection, and runtime out-of-space handling are unchanged. Lane-shard sizing still uses the separate occupancy history and is not changed here.

Read-only probe 20261209T070000804Z-12178-i5a3m6 found the current q3049af root holds lane metadata only; `t-ce555540` holds only `lane.ledger`. No compiler output was observed by this root-level listing.

Red focused run 20261209T065524522Z-7983-8gn7s7 preceded implementation. Final focused run 20261209T065920276Z-11640-eohbr1 passed 10 tests and 143 assertions, including old-history isolation, capacity refusal and reclaim, independent Python and SQLite growth checks, unique inode accounting, invalid incomplete samples, and four concurrent receipt writers across two affinities. Source import check 20261209T065956165Z-12091-n9gkan loaded the compiler lane and growth owners. No compiler, live cache mutation, or actual lane retirement was started.

Changed paths under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/`:

- `🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts`, `🟦️forecast.ts`, `🔣️.json`, and `🧪️tests/🔣️.json`, `🧪️tests/🟦️.test.ts`.
- `🦀️cargo/🗃️unit-cache/🧪️tests/📈️lane-growth/🟦️.ts`.
- `💾️storage/🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts`.
