# Retained-clone integration port (Dec 16)

Log: `🗑️generated/rc-all.txt` (run with 1800 MB, four crates).

## Result
- semio-framework-value-retained-clone-integration: compiles; 9 passed, 0 failed (scalar lifecycle 3, std-collections 4, normal-demand 1, work 1).
- semio-framework-value-dynamic-clone-tests: compiles; 2 passed (owner.rs unit) and 19 passed (🦀️.rs unit); 0 failed.
- semio-framework-value-clone-source-testing: compiles; all targets pass except `resident_record` (12 passed, 2 failed): `native_large_array_placement_cancels_partial_prefix` and `native_large_array_placement_retains_real_prefix_and_source` fail at `📽️projection/🧪️tests/record.rs:55` with `assertion failed: result.is_err()`. Engine behavior drift, not a port issue; untouched.
- semio-framework-value-retained-clone: compiles; all pass except `original-paged-clone` (7 passed, 1 failed): `retained_paged_list_cancellation_preserves_source_and_retires_partial_pages` at `📋️paged-list/🧪️tests/🔬️unit/public.rs:424` (`released_bytes <= fixture.grant.maximum_capacity_bytes`). Engine behavior drift; untouched.

## Changes
- Integration Cargo.toml: added `semio-framework-value-paged-list` dev-dependency.
- `🔮️demands/🧪️tests/🦀️.rs`: ported to `effect` helpers (`admit`, `advance`, `take`, `begin_close`, `close_step`, `driven`), source closed via `next_close_demand`/`close_step`; mounts the shared contract `effect` module.
- `🔗️source/🧪️testing/🦀️.rs`: include_str now points to `♻️retirement/🧪️tests/🧫️fixtures/⏱️work/🔣️.json`.
- Dynamic crate: Cargo.toml gained `semio-framework-value-control-contract` and `semio-framework-value-retirement` dev-deps; `🧪️tests/protocol.rs` dropped the unused private `effect` import and private-state diagnostics; `🧪️tests/private.rs` asserts the binding is preserved through public accessors (`output_ready`, `close_started`, `terminal_is_empty`).
- Outside scope but required: `🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs` referenced missing `drive::Settlement`; replaced with `engine::source::key_frame::Settle` (a concurrent refactor had left it unbuildable).
- scalar and std-collections modules needed no change; none of the mounted modules belongs to a deleted crate.
