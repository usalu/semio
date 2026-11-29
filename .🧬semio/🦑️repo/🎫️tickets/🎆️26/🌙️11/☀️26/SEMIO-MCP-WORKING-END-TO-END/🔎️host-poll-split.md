# Host Poll Split

## Enforcement
Source boundary: `CRATE_HARD_BUDGET` (32 files, 262144 bytes, 4000 lines) in `repo` crate-tree budget, enforced by the Cargo source admission (`📥️source/🎟️admission`) before the compiler; bytes are summed over the cfg(test) source closure including `include_str!` fixtures.

## New layout (`🖥️host/🔁️poll/`)
- `semio-plugin-host-poll` (`📦️packages/🦀️rust`): `GuestPoll` core `🦀️.rs`, `⚠️failure/` flow, `🧪️tests/🔁️phase/` (new test `a_resident_poll_output_is_closed_by_the_guest_and_never_deallocated_by_the_host`, fixture `🧪️tests/🧫️output-release.json`). `Phase::after_decoded_output(resident)` kept.
- `semio-plugin-host-poll-events` (`📥️events/📦️packages/🦀️rust`): leaf Event/Poll JSON projection (`EventJsonSource`, `PollJsonSource`, `PollPage`, `limits_node`, `PollRequestLimits`) with its tests.
- `semio-plugin-host-poll-session` (`🎛️session/📦️packages/🦀️rust`): `GuestPollSession` + failure service + the large Source/Wasm poll tests (`🧪️tests/🦀️.rs`, loaded via `#[path]`).
GuestPoll fields, `Phase`, `invalid`, `scalar_failed`, `control_bytes`, the failure-flow methods and `failure_fields` became `pub` so the session crate can drive them; no behaviour change.

## Bytes (source admission, deltas)
- Before: poll 273,584 of 262,144 (refused).
- After (admission-measured, cfg variants): core ~83-86k, events ~110k, session ~92k lib / ~188k with tests (max 72%).

## Files changed
Cargo.toml (members), Cargo.lock, `🌉️mcp/🧪️tests/🌱️process-arena/members.json`, `🦀️profile/📋️constraints/🔣️.json` (4 entries), `🦀️profile/🧪️tests/📥️consumption/🟦️.ts`, `🌉️mcp/⚙️plugin-runtime/.../Cargo.toml`, `🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🦀️.rs` (imports), poll `🦀️.rs`, `⚠️failure/🦀️.rs`, `📥️events/🦀️.rs`, `🎛️session/🦀️.rs` and `⚠️failure.rs`, `🧪️tests/🦀️.rs` (trimmed), new `🧪️tests/🔁️phase/🦀️.rs`, three crate manifests and project.json files.
Coordinator-reported missing `owned_result`/`OwnedReturn` import in `🎛️session/🦀️.rs` fixed.

## Tests (`repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p <crate>`)
- `semio-plugin-host-poll`: 2 passed (`phase_tests::a_resident_poll_output_is_closed_by_the_guest_and_never_deallocated_by_the_host`, `actor_failure_flow::failure_crossings_use_the_named_abi_exports`).
- `semio-plugin-host-poll-events`: 4 passed.
- `semio-plugin-host-poll-session`: 15 passed (13 `poll_tests`, 2 inline `tests`), after adding `require_core_wire_reserve`/`charge_metadata` as `pub` in core and `pub(crate)` for the session fixtures.
Unrelated interruptions seen and not touched: `semio-plugin-interpreter` over its boundary, `interpreter-imports` mid-edit, `semio-framework-kernel-json`/`manifest-actions` mid-edit.
