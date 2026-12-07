# Browser Command Stall, Root Cause and Fix, 2026-12-06

## Result in one paragraph

The stalled command is not deadlocked and not waiting for an event: it spins on `more-work` waiting for capacity that only the live maintenance pump returns, and in the browser that pump retires about ONE unit per 46 turns. Production of retirement work (hover queries, picks) is faster than that, so the backlog grows over a session and each later command waits thousands of identical turns until the 16384-turn guard faults it. Three framework changes make the drain proportional to the turn's grant instead of to the pump's job-session cadence. The exact capacity the command waits on was NOT isolated (see "Not established"); the native FEM fixtures cannot reproduce the browser, because they call `maintenance_step` directly on every turn and never run the pump session. The fix therefore needs the next wasm build plus the browser probe below to be confirmed.

## Evidence from the browser (headless Playwright, same wasm as the failing matrix)

Deterministic repro, about 3 minutes: `🗑️generated/stall-1206/probe-sel.mjs` (Direct Select, click A, click B, click B, click A, Shift+click B on 2D `:6086`; boots through `matrix-v3/lib.mjs`). A hover-only variant (`probe-hover.mjs`, 450 mouse moves then one click) stalls too, so clicks are not needed. `FEM_GUEST_TRACE=1` records every guest export (`analyze.py` prints polls per command; the recorder keeps only 262144 calls by default and 95 percent of them are `operationClockUs`, so a longer trace needs `GUEST_TRACE_MAXIMUM_CALLS` raised and that import skipped in the published `🌉️bridge.js`; I patched and restored it).

Facts measured in the trace:

1. Pointer commands finish in 43 to 100 polls when healthy. From about the sixth click on, single commands need 2259, 3501, 4925, 7530, 9437 polls and the next one never finishes inside the probe. The same ordinal stalls in repeated runs.
2. While waiting there is no event, no job call, no effect, no UI patch, no presence and no wake. Every input is the plain 89 byte poll. The guest answers `more-work`.
3. The turn cost is constant, 14 items and 1146 bytes (the idle turn costs 6 items and 1062 bytes), in a strict cycle of 46 polls: one 16 KiB birth (`JOB_PAYLOAD_PAGE_BYTES`), a small step at +6, +12 and +16, the release of the 16 KiB at +19 and one 62 to 71 fuel turn at +31 whose byte cost creeps (1147, 1162, 1218, 1226). That is the lifecycle of one live maintenance pump session (`maintenance_pump` in `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns`): it is a bounded job that needs spawn, step, outcome, checkout and acknowledgement turns, and each such session performs ONE maintenance unit.
4. The command finishes without any trigger after N cycles, N varying with the session (22 to 205 cycles seen), then completes in two turns. The wait therefore counts maintenance units, not time and not host events.
5. After a 60 s idle gap the next click stalls again: the guest answers `idle`, the host issues no polls, so nothing drains between commands.
6. The per-turn grant in the browser is the whole lifetime stock (about 2^31 items), so the work per turn is limited by the one-unit-per-step discipline, not by the grant.

## Why native did not reproduce it

`🧪️testing/🧪️artifact-app-laws` fixtures (`dispatch_fixture_action`, `settle_registered_typed_operation`, `LiveCleanupFixture`) call `maintenance_step` (or `plugin_step_live_cleanup` once) directly per turn and never run the pump job session, so every unit of backlog costs one turn natively and 46 in the browser. A 450 hover native flood (`pointer_stall` below, with 2 turns per hover like the browser) leaves zero returned snapshot reads and the next pointer command needs 685 turns, edit 128 turns, with and without the fix. A faithful repro needs `poll_kernel` with the real command ingress and the pump session; the harness exists for the test app (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract/👥️interaction-presence-and-child-fixtures`, `reactor_native_command_poll`) but not for FEM (it needs the `semio-hub-fem` plugin bundle).

## Not established

Which capacity the stalled command waits on. Candidates read from source, all freed only at one item per maintenance unit: returned snapshot reads of the document and interaction store (`SNAPSHOT_READ_LEASE_CAPACITY` 1024, headroom 16, each returned FEM document root is hundreds of one-item retirement steps; `start_typed_command_operation` waits on `snapshot_read_headroom` and drained one item per call), the 16 action ingress slots (`stage_action_source`, `action_source_capture_ready`), displaced owner queues. The 16 KiB per cycle and the 40 and 56 byte capacity steps in the unit turn point at the pump session and a small retained string, not yet at one of these.

## Changes

1. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs`: `EnvelopeJobs::snapshot_read_headroom` retires returned reads in a loop for as long as the turn's grant lasts, the turn does not yield and every item still moves the retirement (it retired one item per call). Callers: typed command start, render reserved jobs, render projections.
2. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs`: `maintenance_ladder_under_pressure` also reports returned snapshot read pressure (the ladder already visited that unit first under pressure, but the turn never repeated the pump step for it).
3. Generic lever, independent of which capacity is waited on: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs` counts the consecutive turns a retained generic command ends unapplied (`COMMAND_MAINTENANCE_WAIT_TURNS` 8; the count ends with the command), `⚛️reactor/🔄️turn/🪜️entry-lifecycle-and-retirement/🦀️.rs` then repeats the live cleanup step up to `LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN` (32) times inside the turn while `plugin_live_cleanup_has_work` (new, `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`: any live instance whose `maintenance_terminal_is_empty` is false) holds. A waiting command thus gets up to 32 pump steps per turn instead of 1, about a 32 times shorter wait, and an idle reactor is unchanged.

Concurrent work noticed in the same files (not mine, left as found): a peer rewrote the stall guard (`⏱️command-stall`, `CommandTurnLedger`, quiet only when a turn paid nothing) and added `drain_failed_command_sources` for failed commands, the same theme (a command must not wait for the slow background pump). With the peer's guard a waiting command that pays an equal price every turn no longer faults, it just keeps waiting; changes 1 to 3 shorten that wait.

## Tests

- 2D `pointer_stall::a_hover_flood_never_starves_the_next_command_of_its_snapshot_reads` (`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/.../✏️editor/🧪️tests/🖱️pointer-stall/🦀️.rs`, registered in test exe `editor_app_2`), 3D twin in `.../🧊️3d/.../✏️editor/🧪️tests/🖱️pointer-stall/🦀️.rs` (also `editor_app_2`): 450 hover queries (`begin_local_interaction_query`, acknowledge pages, 2 host turns each) under `arm_host_turn_grant(INTERACTIVE_COMPONENT.preparation)`, then the next pointer move (2D) and edit (2D and 3D) must finish within 1500 host turns (`HostTurnFuelGuard::turns`). It PASSES before and after the change (685 and 128 turns): it guards the read-return path but does not discriminate; it is not a reproduction.
- Unit law `command_ingress_turn::maintenance_wait_tests::a_waiting_command_requests_repeated_cleanup_until_it_completes_or_another_command_arrives` (turn crate, `cargo test --lib maintenance_wait`): passes.
- Native runs with all changes: 2D `editor_app_2` 76 passed, 0 failed (skipped as too slow for a cap: `declared_verbs`, `history_edits_end_to_end`, `edit_undo_redo_add_region_sequence`); 3D `editor_app_2` 60 passed, 0 failed (skipped: `declared_verbs`, `history_edits_end_to_end`, `results_*`, `add_solid`, `edit_undo_redo`).

## How to confirm after the next wasm build

Run `node 🗑️generated/stall-1206/probe-sel.mjs` (2D) and `probe-hover.mjs`: before the fix a command from the sixth click on needs thousands of polls and `has not answered` appears; after it each command should stay near 100 polls. `analyze.py trace.json` prints polls and milliseconds per command. If it does not improve, the waited capacity is not maintenance-drained; then capture the trace with the raised recorder limit and look for the first turn whose cost leaves the 46 cycle.

## Files

Changed (framework, root `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\`): `🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs`, `🪜️maintenance-ladder/🦀️.rs`, `⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs`, `⚛️reactor/🔄️turn/🪜️entry-lifecycle-and-retirement/🦀️.rs`, `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`. Tests: the two `🖱️pointer-stall/🦀️.rs` files and one `mod pointer_stall;` line in each `🧪️tests/🔬️app-2/🦀️.rs`. Inputs kept in `🗑️generated/stall-1206/`: `probe-sel.mjs`, `probe-hover.mjs`, `analyze.py`, `build.sh`.
