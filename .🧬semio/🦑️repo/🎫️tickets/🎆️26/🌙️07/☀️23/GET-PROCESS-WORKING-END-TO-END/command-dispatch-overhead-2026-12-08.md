# Command dispatch overhead per ephemeral hover (2026-12-08)

Question: where do the 17 to 20 ms of framework cost per `worldPointerMove` go, and how much of it is harness?

## Method

- Benchmark: `placement_latency` in `✏️editor/🧪️tests/⏱️placement-latency/🦀️.rs`, target `process3d_undo_latency`, profile `prototype` (inherits `dev`, so opt-level 0).
- Phase timers split each command into `dispatch_fixture_action`, `settle_framework_reserved_admission` and the typed-operation settle.
- Counter-based work measure, which does not depend on the machine: the existing `typed_operation_unit_census()` (units per ladder), the original work units the step context spent (`original_work_units_spent`) and the settle turns (`settle_registered_typed_operation_within`).
- `sample` (macOS, 1 ms) of the test process over 400 hover moves plus 400 `select` moves, attributed per call path under the benchmark's `act`.
- Raw logs: `🗑️generated/cmd-overhead-{1..5}.txt`, sample `cmd-overhead-sample.txt`, analysis scripts `cmd-overhead-{tree,self,callers}.py`.

## Findings (native, per move, opt-level 0)

| Phase | ms |
|---|---|
| `dispatch_fixture_action` | 7.1 to 7.3 |
| `settle_framework_reserved_admission` | 0.008 |
| typed-operation settle | 12.6 to 13.5 |
| total | 20 |

Counted work per hover (identical on every move and on every run, so it is a stable regression signal):

| Counter | Value |
|---|---|
| settle turns | 17 |
| typed-operation units | 154 |
| of which `store` | 110 |
| of which `page` (one host round trip each) | 23 |
| of which `latestWins` | 12 |
| of which `worker` | 6 |
| of which `retirement` | 2 |
| of which `idle` | 1 |
| original work units | about 16,000 |
| result lanes reached | `WindowTransient` only |

## Harness cost versus runtime cost

The harness is not the problem. Inside the hover's `act`, by sample count:

| Where | Share |
|---|---|
| `ensure_fixture_cancellation_issuer` (fixture birth loop per call) | 0.8 % |
| `take_fixture_result_page` | 1.4 % |
| `fixture_renew_turn`, `retain_registered_ownership_receipts`, `has_pending_typed_operations`, quiescence checks | below 0.5 % each |
| the settle loop's 1 ms sleep on an idle turn | not seen in the sample (1 idle unit per move) |

About 97 % is the real per-command pipeline of the plugin reactor runtime:

| Where | Share | What it is |
|---|---|---|
| maintenance ladder (`maintenance_ladder_step`, 42 positions per pass, 27 stage demands) | about 53 % | retirement of the command's retained custody (worker job `close_step`, tool overlay, typed operation lifecycle) and demand quoting for every rung on every pass |
| typed-operation publication ladder (`advance_typed_operation_publication_turn`, ephemeral one-item store: prepare, cursor, preflight, publish, ack, close) | about 23 % | 110 `store` plus 23 `page` units to publish one `PlacementHover` mutation of 4 small fields |
| `handle_action` admission (`command_admission`, qualification, host event route, lease settle) | about 16 % | qualification and capture of the host event route |
| framework `_platform_memmove` | 17 % of self time | large async state machines moved by value, spread over hundreds of call sites (no single hotspot) |

What is absent from the profile, which falsifies the hypotheses in the brief: no persistence, no journaling and no history work (`finish_recorded`, command log and journal frames are 0 to 30 samples out of about 7,300), no document or config snapshot, and no JSON serialization of the document (`pack_json` 37 samples). The hover reaches only the `WindowTransient` lane. The cost is the generic bounded-work lifecycle itself: every command is admitted, computed as a retained worker job, published through a one-item ephemeral store with one semantic unit per call, acknowledged through a result page, and retired through the maintenance ladder.

The `prototype` profile is opt-level 0. `📏️incremental/🏎️bench/🔓️open` documents about 3 times more fuel per second at opt-level 3 (4 M versus 13 M fuel/s). An optimized build would therefore be about 6 to 7 ms per hover, still far above the target of well under 1 ms.

## Why there is no fast-path patch in this report

The brief asks that ephemeral local-only transient commands skip persistence and admission. The data shows that persistence is already skipped (lane set is `WindowTransient` only) and that the remaining cost is the bounded-work lifecycle that every command shares. A fast path therefore means bypassing the worker job, the one-item ephemeral publication and the ladder retirement for a command class. That touches four coupled protocols at once and cannot be made safely as a local change:

- the retained command job and its cancellation lease (`ArtifactRetainedCommandJob`, `MountedTypedCommandFullOperation`);
- the host's result-page ACK for the `WindowTransient` lane (23 `page` units are inherently one host round trip each);
- the retained-grant accounting that every unit pays (`original_lifecycle_step`, `with_retained_loan`);
- the `UiDirtyScope` delivery through `take_typed_operation_ui_progress`.

Each of these is guarded by its own laws in `🧪️tests` of the plugin crate, and each verification cycle of the plugin crate on this machine costs 30 to 60 minutes of queue and build. A partial bypass would diverge from the persisted-command path and break CQRS parity. I did not land one.

## Recommended runtime change (design, not implemented)

An existing single-unit lane already serves ephemeral local-only state: `publish_mounted_typed_inline_interaction_unit` and `apply_interaction_writes` apply one interaction transition as ONE unit and queue no result page ("the host has nothing to acknowledge"). The long-term fix is to give the placement hover the same shape instead of a window-transient store publication:

1. Declare the placement hover as a framework interaction domain (hover) next to `PROCESS3D_INTERACTION_DOMAIN`, schema-first, so `worldPointerMove` publishes an `InteractionWrite`.
2. Run commands whose contract is exactly `{Interaction}` through the latest-wins lane without a worker job (the lane exists: `advance_latest_wins_command_one`).
3. Make the maintenance ladder O(live owners): visit only rungs whose owner reports work (a per-owner dirty flag) instead of quoting all 42 positions on every pass, including the last empty pass of every step.

Expected effect: `store` plus `page` units drop from 133 to about 1, and the ladder walk shrinks with them. This must be verified on an optimized lane, not on `prototype`.

## Regression test

`hover_framework_work_is_counted_and_bounded` in `✏️editor/🧪️tests/⏱️placement-latency/🦀️.rs` asserts, over 24 hovers after a warm-up hover:

- every hover reaches only the `WindowTransient` lane (no document, config, draft or presence lane);
- mean typed-operation units at most 230 (measured 154), mean settle turns at most 24 (17), mean original work units at most 24,000 (about 16,000);
- at most 4 idle units and at most 10 worker units per hover (measured 1 and 6);
- the slowest hover command stays under 250 ms (generous, machine independent).

The counts are deterministic; the ceilings carry 40 to 50 % headroom. A future fast path should lower the ceilings in the same change. The test also prints a per-phase breakdown for hover and for the `select` baseline (`[PLACEMENT] hover: ...`, `[PLACEMENT] select: ...`).

## Verification

See the final section of this file for the run status of the targets.

### Run status (honest account)

- Run 4 (`🗑️generated/cmd-overhead-4.txt`, exit ok, 1 test passed): profile and counters above; `placement_hover_on_the_demo_with_every_extension_catalog_is_bounded` passed with the instrumented `act`.
- Run 5 (the full `process3d_undo_latency` target with the final test file, including `hover_framework_work_is_counted_and_bounded`) never started: the capacity scheduler held it for over an hour behind other agents' jobs ("general lane waits for room: needs 4000 MB, 512 MB free"; head-of-line command needing 6144 MB). I cancelled it so it would not run unattended. The final file parses (`rustfmt` accepts it), but it has NOT been compiled or executed in its final form.
- No runtime source was changed, so the plugin runtime and the other process3d targets (`process3d_panels_catalogue`, `process3d_panels_workshop`, `process3d_workpiece_window`, `process3d_interaction_behavior`, unit) are unaffected by this work and were not rerun.
- To verify: `repo capacity run --memory=4000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor --test process3d_undo_latency -- --nocapture --test-threads=1`. If a ceiling in the new test is too tight on some machine, the printed `[PLACEMENT] hover: units=... settle_turns=... work_units=...` line gives the measured values (expected 154, 17, about 16,000).

## Implementation status of the two mandated fixes (2026-12-08, late)

Nothing has landed in the runtime. A trial that made empty ladder positions free of fuel was applied and then reverted, because it risks unbounded re-stepping of an idle but non-terminal ladder. The measurement run of the benchmark (`process3d_undo_latency placement`) is queued on the capacity gate against the unmodified runtime and will supply the "before" numbers. No "after" numbers exist.

### Ladder work registry (design, not built)
- Add a `MaintenanceWorkRegistry` (a bitset over `MAINTENANCE_POSITIONS`) to the maintenance state next to `fixed_unit_won_last_pass`.
- Each owner marks its position dirty at the point it gains maintenance work: retirement queues, closures, peer and presence retirements, pressure transitions and tool operations entering the Worker stage.
- `maintenance_ladder_unit_step` and `maintenance_ladder_demands` visit only dirty positions in the unchanged fixed-priority and rotation order. A dirty position whose quote is empty is cleared and charges the same bounded `consume_fuel(1)` once, so fuel stays bounded.
- A debug law cross-checks the registry against the full predicate walk, so a missed mark fails a test rather than stalling a retirement.
- Blocker: the owners are about 28 rotating stage collections plus 14 fixed units spread over many modules. The marks have to be added at every insertion site, and the archive-stall laws (`archive_gate`, `starve`, `expire_archive_stall`) have to be re-run against the change.

### Single-unit ephemeral-write lane (design, not built)
- `InteractionWrite` is `{domain, targets: [{granularity, id}], merge}`, a selection and hover write by id. The placement hover carries a continuous position, the armed utility, a machine id and a capability id, so it cannot be expressed without encoding values as ids.
- Schema-first design: a typed `EphemeralWrite` emit field, a new result lane variant next to `TypedOperationResultLane::Interaction`, and a new `ArtifactToolPublicationLane` variant. It is published by a `publish_mounted_typed_ephemeral_unit` twin of `publish_mounted_typed_interaction_unit` as ONE unit with no result page.
- Process3D then declares `worldPointerMove` and `placeCapability` on the new lane instead of `WindowTransient`.
- Blocker: the lane threads through the full-operation state machine, the page plan, ACK and retirement. About 79 files reference the interaction lane (runtime, wire, schema, laws). I could not land that without iterative builds, and builds are waiting 10 minutes or more on the capacity gate.

### Regression test
`hover_framework_work_is_counted_and_bounded` still asserts the `WindowTransient` lane. It has not been compiled in its final form. Its ceilings (230 units, 24 turns, 24,000 work units) are the pre-fix values and have not been tightened.

## Ladder work registry: status (2026-12-09)

Implemented, compiled in the ladder crate, not yet measured.
- `maintenance_stage_has_work(stage)` is a registry of 27 rotating stages. Each reports pending work from its owner's occupancy (`ArtifactFixedRegistry::is_empty` or the same early-out its quote uses). Idle rotating positions are skipped without a quote or fuel. One `consume_fuel(1)` per pass keeps fuel bounded. The skip is disabled while a document archive load is pending, so archive-stall behaviour is unchanged.
- Cross-check: `assert_idle_position_quotes_nothing` panics when a skipped position still quotes work. It is on by default in debug builds, and the measured `act` turns it off.
- The oracle caught a real bug: `maintenance_position_stage` forgot the `position - 1` shift of `maintenance_unit_at`, so every skip was mapped to the neighbouring stage. It is fixed, and `load_demo` in the placement-latency and undo-latency tests re-enables the oracle.
- Not run: the "after" numbers and the plugin law targets. Three benchmark builds failed on host disk exhaustion (`No space left on device`, lane p033718 at 31.9 of 32.0 GiB with nothing reclaimable), never on a compile error in this change.
