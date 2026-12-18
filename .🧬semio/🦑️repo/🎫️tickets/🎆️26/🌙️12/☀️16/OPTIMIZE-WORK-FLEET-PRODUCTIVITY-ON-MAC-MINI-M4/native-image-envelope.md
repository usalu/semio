# Native image envelope on 256 GB workers

## Root cause
`repositoryCacheBudgetV1` (`budget/🟦️.ts`) and `repositoryStrictStorageV1` (`enforcement/🟦️.ts`) sized every unborn partition with `pinnedPartitionCapacityV1`: the receipt capacity, else the declared capacity. The host-aware sizing (`pinnedCapacityV1`, `hostShareCapacityV1`, policy `hostSharePercent` and `needBytes`) existed and was oracle-tested, but nothing called it.

- rust: declared 96 GiB (`103080263680`) -> refusal "needs 96.1 GiB" (96 GiB envelope + 0.1 GiB initial extent, `nativeImageSparseAdmissionBytesV1`).
- dependencies: declared 32 GiB -> "needs 32.1 GiB"; its `hostSharePercent: 20` / `needBytes` were never applied.

The admission itself is right: `hdiutil resize` refuses sizes beyond host free bytes even for sparse images.

## Fix
- `budget/🔣️policy.json`: rust gets `hostSharePercent: 40` and `needBytes` 24 GiB (all platforms).
- `budget/🟦️.ts`: partition capacities use `pinnedCapacityV1(dir, declared, hostSharePercent, needBytes)`.
- `enforcement/🟦️.ts`: strict storage (rust) uses the same function with the rust rule of the budget policy, so both agree.
- Unborn capacity = min(declared, platform image cap, max(share of free, need)), MiB-aligned. A born image keeps its receipt capacity. Growth later goes through the existing grow path (host-short outcome).
- A host with fewer free bytes than `needBytes` is refused up front by `requireRepositoryPartitionFitsHostV1` (bilingual message), so g1-m12 (15.3 GiB free) still needs disk freed; g1-m14 (28.6 GiB free) now fits dependencies (27.2 GiB need + 0.1).

## Tests
`budget/🧪️tests/host-share.json` + `host-share.test.ts` (new): pinned host free 30/70/400 GiB give rust 24/28 GiB/at most declared; strict storage equals budget rust. Passing. `directory declarations agree with the portable ledger vectors` fails independent of this change (darwinCompilerParent missing from its fixture base).
