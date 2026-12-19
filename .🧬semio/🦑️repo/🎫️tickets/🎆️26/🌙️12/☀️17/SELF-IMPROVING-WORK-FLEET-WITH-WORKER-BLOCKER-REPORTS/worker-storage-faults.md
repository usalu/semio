# Worker storage faults (case sensitivity, capacity, rust image sizing, leases backing)

Evidence: `repo blocker show`, `/Users/Shared/semio-store/v1/origins/<origin>/ready-log-*-failed.txt`, `.🧬semio/🦑️repo/🚧️blockers/*.jsonl`, `partitions.json` of each origin. The worker stack lines (for example `case.ts:43`, `directory/🟦️.ts:126`, `budget/🟦️.ts:108`) do not exist in the current tree: workers run older sealed snapshots.

## 1. Case-sensitive host filesystem required (g1-m11-45, m14, m16, m02)
- Not a generic directory partition fault. Plain directory partitions already allocate fold-safe on case-insensitive APFS (`caseInsensitive` is in `foldSafeRefusals`, anchor `caseFold`, `🪞️fold` tests).
- The refusal comes from the Darwin compiler guard (`🏗️compiler/🔠️case.ts`, `🏗️compiler/🟦️.ts`), which needs a case-sensitive compiler backing; the clean solution there is the funded case-sensitive mounted lane (`repositoryCompilerLanePresentV1` already skips the original when a lane exists). That is the darwin compiler-lane work (uncommitted changes of another agent: `♻️retire`, `⚓️active.ts`, `🛠️setup.ts`), not touched here.
- m11 now fails further on: "Canonical account-owned Darwin compiler fence required" (g1-m18-148). Triaged as duplicate of that.

## 2. Directory partition capacity exceeded (g1-m07-96, g1-m07-98)
- Cause: `withNativeStorageReadCustodyV1` (`💾️storage/🟦️.ts`) measured every read check with mode `recheck`, which the directory meter gates (`gate(0)` refuses once the tree is over `maximumPhysicalBytes`). A read of an over-full partition (here the `build:implementation-source` snapshot read; m07 holds `cache/compiler` at 27.5 GiB, the partition that is full) failed before anything could be reclaimed, and a worker that cannot read its own implementation can never pick up a fix.
- Fix: the read custody now measures with the removal-only `reclaim` mode (zero bytes, reads and deletes, never refused), the mode introduced by `full-partition-reclamation.md`. Writes (`reserve`, `commit`, owner acquisition `recheck`) stay gated.
- Test: source contract in `💾️storage/🧱️fixed/🧪️tests/🟦️.ts` (read custody uses `reclaim`, not `recheck`); behaviour of `reclaim` on a full partition is covered by `📁️directory/🧪️tests/🧹️reclaim` (SQLite oracle). Result: the suite ran 7 tests, 5 pass; the 2 failures (`selects every declared desktop platform ...: Expected directory-partition, Received mounted-image` and `disposable fixed retirement ...`) concern backend selection on darwin, i.e. the lane work in the tree, not this change.

## 3. Rust cache image 24640 MiB vs ~11000 MiB free (g1-m12-386 and 8 more) and envelope disagreement (g1-m12-20, g1-m12-91)
- Envelope disagreement: current tree is consistent. Sweep (`worker-storage-sweep.ts`, pinned host free 6 to 200 GiB): budget rust capacity equals strict storage capacity and equals `pinnedCapacityV1` for every partition (host-fit sizing, committed 12-18 07:06; `host-fit.test.ts` already asserts budget = strict = independent Python oracle). The workers ran the older snapshot. Resolved.
- Image does not fit host: by design (`requireImageFitsHostV1`, floor 24 GiB because `hdiutil resize` refuses a size beyond the host free bytes, and a compile in a smaller image exhausts mid-command). The automatic reclaim already runs before the refusal ("freeing derivable caches first", all collectors) and freed 0 B on m12: the host really holds 233 GiB with 10 GiB free (`partitions.json` of m12: `t` image 11.1 GiB allocated for a capacity of 8 GiB, `.🧬semio` 11.9 GiB, `.git` 19.7 GiB). No sizing rule can create a 24 GiB sparse image there; lowering the floor only moves the failure into the compile. Left as one representative blocker (g1-m12-386); the eight siblings are triaged as duplicates. Follow-up for a capacity owner: reclaim host blocks of bloated non-elastic images (`t`, `p` 44 GiB allocated for 31 GiB on m11) and leaked fully allocated `birth-*` images (8 GiB each on m02, m07, m15, m18).

## 4. Published leases partition is missing its directory backing (g1-m08-31)
- Old wording ("Run repo doctor ..."); fixed by the Group 2 change of `fleet-native-storage-faults.md` (rebirth unless another volume still holds the data root; new text in `🧬️schema/📥️dependencies.json`). Rust test status below.

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` (read custody measure mode)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/🟦️.ts`
- `worker-storage-sweep.ts` (this folder, sizing sweep script)

## Blocker decisions
- Resolved: g1-m12-91, g1-m12-20, g1-m08-31, g1-m07-98.
- Duplicate: g1-m07-96 of g1-m07-98; g1-m11-45 of g1-m18-148 (compiler lane); all other "rust cache image needs ..." blockers (about 205) of g1-m12-386, which stays open as the representative of the genuine host-capacity shortage.

## Not verified
- The Rust doctor test (`names_a_data_root_on_another_volume_as_a_surviving_mount`) did not finish within the tool time limit via `repo test-rust` or `cg.sh`; it compiled the crate only.
- `repo typecheck` not run.
