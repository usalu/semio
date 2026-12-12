# Result PS3 (12/11 22:5x): PS2 follow-up, Rust twin, images policy, storage test types

## Done
1. Rust twin of the `lane-charges` journal verdict (`🧹️whole/⚖️decisions/🦀️.rs`, crate `semio-framework-native-storage-whole-decisions`): compiled and tested via `repo cargo`, 4 tests pass, including `journal_verdicts_follow_the_corpus_and_the_independent_sqlite_classification` (the shared corpus, which the TS and Python oracle also answer). No Rust edit was needed.
2. Images policy (`📦️budget`): decision is that 32 GiB is the unmap limit and the only declared image bound. The declared elastic `maximumBytes` (a policy bound, not a runtime ceiling) therefore equals 32 GiB for every partition. A rotatable image above 32 GiB is a runtime state reached through the host ceiling of `nativeImageGrowCeilingBytesV1`; the policy never declares it. Changes: `🔣️policy.json` `elastic.rust.maximumBytes` 128 GiB -> 32 GiB; `🧬️schema/🔣️.json` elastic `maximumBytes` maximum 128 GiB -> 32 GiB, so the schema now refuses a larger declaration (the independent Python model in the test already did).
3. Rust budget twin fixtures that PS2's `state` partition left stale: `🧪️tests/🧫️fixtures/budget-reader.json` (base gets `state.*`, `partitionBytes` +2148532224, `headroomBytes` recomputed; the cases `oversize-existing`, `zero-headroom`, `maximum-headroom` recomputed) and `🧪️tests/🦀️.rs` (partition count 8 -> 9).

## Verified-by
- `repo cargo test -p semio-framework-native-storage-whole-decisions`: 4 pass.
- `repo cargo test -p semio-framework-repo-cache-budget --lib`: 4 pass (it failed 2 before the fixture fix). `-p semio-framework-repo-cache-elastic --lib`: exit 0, 0 tests.
- `repo test-file` images tests: 8 pass (were 2 failing); budget tests: 28 pass; shards 8 pass.
- `repo typecheck` of the images and budget test files: 0 diagnostics.

## Not done
- Test-only type errors elsewhere in the storage area: the two files above are clean, and I did not find others. I did not re-run typecheck on the other storage test files PS2 touched (store, reservation, reset, layout); their reservation owner test was not re-run.
- Nothing run on a live image.
- INSTALL REQUEST (PS3): JSON policy and schema only (TS side), via replica and sealed implementation promote. The Rust budget twin reads the policy through `include_str!`, so a native rebuild picks it up: `semio-framework-repo-cache-budget` should be included in the next native install.
