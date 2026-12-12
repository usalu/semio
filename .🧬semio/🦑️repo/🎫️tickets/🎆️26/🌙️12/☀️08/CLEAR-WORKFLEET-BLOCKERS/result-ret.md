# Result RET: retirement quote disagreement and silent empty progress (2026-12-11)

## Done
- Root cause lives in `ControlledRetirement` (`semio-framework-value-retirement`, `🎮️controlled/🦀️.rs`): the body-less piecewise quotes `next_copy/release/depth_byte_demand()` quote at `close_body.unwrap_or(0)`, so before a close is selected they disagree with `next_demand(body)` for the body later stepped; `next_demand(body)` is the only exact quote.
- Loud fault: `ControlledCore::refuse_repeated_denial` (called from `step_with`) faults with InvariantViolated "same insufficient grant repeated; grant next_demand" when the identical denied (grant, body, work units, quote) repeats `DENIAL_REPEAT_LIMIT` (256) times with unchanged state. First attempt at 2 repeats broke a legitimate bounded stall (the VCS close test tolerates up to 63 empty turns), so the limit is 256; any real livelock hits it.
- Callers migrated to the single `next_demand(body)` quote: os flow vcs test `🌿️vcs/🧪️tests/🌿️vcs/🦀️.rs` (also removed a duplicated zero-item denial that now counted as a repeat), os store `♻️bounded-value-retirement/🦀️.rs` (two sites), os store `✂️clamp/🧪️tests/🦀️.rs` (`retire_bounded`, fixed-point body), and `flow-vcs/🏁️complete-route-round-trips-and-close-receipts/🦀️.rs` (grant copy was narrower than the quoted copy, stalled forever; now `copy.max(demands.copy_bytes)`).
- New tests in `🎮️controlled/🧪️tests/🦀️.rs`: `original_controlled_multibyte_release_drains_under_the_single_body_quote` (5x "雪") and `original_controlled_repeated_insufficient_grant_faults_instead_of_livelocking`.

## Verified-by
- `repo cargo test -p semio-framework-value-retirement`: all targets pass (controlled-retirement 17/17).
- `-p semio-os-store-tests-09 --lib bounded_value_retirement`: 8/8.
- `-p semio-os-flow-vcs-laws --lib original_vcs_close`: pass. Full vcs crate: 6 other failures unrelated to retirement quotes (fixture path outside CARGO_MANIFEST_DIR for `default_flow_example_dsl_round_trips`; "original work requires its original caller loan" etc.), not investigated.

## Not done
- Clamp test (`semio-os-store-tests-02`) not run: its lib fails to compile on an unrelated unresolved import `semio_framework_value_testing_admission`. Edit written, not run.
- The piecewise API is NOT removed: it is a required method of `ErasedSnapshotRetirement` (111 impls) and of the engine-level cursor traits (~160 impl files, ~650 call sites, 250 files using ControlledRetirement). A removal is a separate mass-migration wave; until then new callers must use `next_demand(body)`.
- Size: `🎮️controlled/🦀️.rs` grew by roughly 1 KB (SPL owns the source-boundary split; I did not split).
- Runtime code changed (controlled retirement frontier): INSTALL REQUEST filed.
