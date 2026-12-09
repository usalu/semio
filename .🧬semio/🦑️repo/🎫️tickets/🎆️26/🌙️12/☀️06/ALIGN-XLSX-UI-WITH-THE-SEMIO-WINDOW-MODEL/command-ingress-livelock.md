# Command ingress livelock under the interactive grant (2026-12-08)

## Root cause (three coupled defects, one invariant)

Invariant broken: capacity an effect may birth must never exceed the release it may later fund. One indivisible backing retires whole in one step.

1. Not the manifest `close_step` itself and not the poll kernel. The command receiving's metadata parser (`OriginalManifestMetadata`, and the command parser) reserved a value stack of `max_depth * 8 * 48 B` = 1,572,864 B with `max_depth = 4096` taken from the preparation grant. The interactive grant releases at most 1,048,576 B per turn, so the close demand `release_bytes: 1572864` was never fundable: `close_original_admission` answered zero-progress Pending forever (gate `manifest#retirement-slice-spent-nothing`, ~63 paid no-op depth steps per turn before it).
2. Once the stack fits, one close step spends nearly the turn's whole release; the typed-operation continuation in the same turn then had items (turn reserve) but 256 release bytes, and `start_typed_command_operation` retired its admission-proof alias in a bare `while` loop with no progress check: an unbounded in-turn spin (no yield; frozen clock).
3. The turn reserve held only items and the page grant, not release bytes.

## Fix

- `pack-record-retained` value cursor: `RetainedValueCursor::stack_bytes_for_depth`, `depth_for_release`.
- `pack-intrinsic`: `limits_releasable_within(limits, release_bytes)` narrows depth and `max_segment_len`; the materializer refuses frame stacks and containers above the segment.
- `MountedOwnerPolicyV1::turn_release_share()` = half the per-turn release ceiling (ingress half, continuation half).
- Manifest ingress (`ingress_pack_limits`, three call sites) parses under limits releasable within that share.
- Job context: `TurnFloor{items,release_bytes}`; `reserve_turn_floor(TurnFloor)` also holds back release bytes (at most half of what is left, `release_bytes_held_back`); `plugin_typed_operation_turn_reserve` returns it.
- `typed-command` mount: the alias retirement loop now fails typed (no spin) when a step spends nothing.
- Removed `#[ignore]` from `worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant`; re-registered `mod shell_commands` in the editor_laws unit file and the two dev-dependencies (`semio-framework`, `semio-plugin-reactor-jobs`) in the base Cargo.toml: both had been overwritten by a concurrent editor between 09:28 and 09:42.

## Laws

- Language-neutral: `pack/intrinsic/retained/tests/releasable-limits/json` (limits table, stack within release, bounded close under the grant, and the unnarrowed default depth stalls).
- `job/context/tests/turn-reserve/json` extended with release bytes.
- The palette law under the 64-item grant (end to end).

## Results (exact)

- Base lib: `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.07s`
- Base editor_laws (incl. the formerly ignored law): `test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.83s`
- Strict lib: `test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.50s`
- Transitional lib: `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.71s`
- typed-ops lib: `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- reactor-turn lib: `test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s`
- reactor-turn-tests: `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- job-context original-turn-reserve and original-park-state: `1 passed; 0 failed` each
- pack-intrinsic: `test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s`; pack-record-retained: `31 passed; 0 failed`
- NOT green, not caused by this change as far as seen: `semio-plugin-mounted-owner` lib, 5 tests panic with `explicit mounted output authority` (fixture setup); I did not run it before my edit.

## Open

- Live `adaptive-not-admitted ... refused=None` add-worksheet stall (coordinator): same Worker-stage starvation family; not reproduced in the harness and no separate law written. The harness law now passes under the 64-item grant; the live wasm build predates the reserve and this fix, so rebuild before judging.
- UI arena isolation after a panic ("stale UI value owner"): not changed; with the law green it no longer triggers.
- Framework files are stable now (last edits: pack-intrinsic tests, shell-commands docstring).
