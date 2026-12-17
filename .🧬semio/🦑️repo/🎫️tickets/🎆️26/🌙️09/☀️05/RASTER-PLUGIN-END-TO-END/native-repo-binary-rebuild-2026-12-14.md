# Native repo binary rebuild and Rust tests (2026-12-14)

## Built
- Waited for process 68589 (raster cargo test) to exit, then `repo cache gc --area=rust`: Rust build image 87 % -> 25 % used (4.3 GiB -> 24 GiB free).
- Official route: `repo run repo-mcp:install` (the install named in `reinstall.json` of the admission schema; the self-reinstall flight runs the same). Exit 0, compiled today's Rust changes without errors.
- New generation `e2763c1850b9382e870fec565f43f26f5510152cc2ec6123415d6718d2da3751` (previously `69ac5bfd...`), `~/.local/share/semio/repo/g/e2763c18.../repo`; `~/.local/share/semio/repo/current.json` points to it and `~/.local/bin/repo` dispatches to it. Every `repo cargo` run after the install executed from that path.
- Note: the launcher at `~/.local/bin/repo` stays the same file; the native binary is the generation directory.

## Tests (`repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --manifest-path ... -p ...`)
| Crate | Result |
|---|---|
| semio-framework-repo-cargo-lanes | 29 pass, 2 ignored (env-driven children); includes `the_disk_admission_equals_the_typescript_vectors` and `a_second_build_waits_for_disk_room_while_the_first_is_still_growing` |
| semio-framework-repo-cargo-image-shards | first run 20 pass, 3 fail; after fixes 23 pass (incl. the disk-full detection test) |
| semio-framework-native-image-shard-growth | 8 pass, incl. `oracle::the_growth_plan_equals_the_python_oracle_on_every_case` |
| semio-framework-capacity-decision | all pass (queue clamp, 15 tests over 7 targets) |
No exit 75 occurred; the growth run waited about 6 minutes in the capacity queue.

## Fixes made (pre-existing failures in image-shards, not caused by today's fixes)
1. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🖼️image-shards/🧬️schema/shards.json`: the Rust copy of the shard schema was stale against the TypeScript schema: `volume.hostFloor.maximumBytes` 96 GiB -> 32 GiB and new `volume.hostGrowth`.
2. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🖼️image-shards/🧪️tests/🧫️fixtures/🔣️.json`: row "a reserve of zero" expected a refusal for headroom 25; the schema allows headroom 0. Now "a headroom of zero", headroom 0, accepted.
3. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🖼️image-shards/🧪️tests/🦀️.rs`: the partition test assumed its scratch dir lies outside every partition; under the lane temp dir it lies inside the real one. It now compares against `partition_of(&base)`.

## Files changed
The three files above. No Rust source of the fixes needed edits.
