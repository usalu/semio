# 🎡️ Document load pacing in `semio-os-mcp`

## Cause

One maintenance step costs the guest five host turns. The live cleanup pump takes one caller event per `run_runtime_live_cleanup_turn`, and one step is a cycle of five events: step the job (maintenance), publish its checkpoint, acknowledge, resume, retire the delivered page. In practice the reactor loop (`drive_turn_retirement`) pumps once per turn, so four of five host turns move nothing.

Measured (copy of the running host, copied space, `SEMIO_LOAD_TRACE=1`):

- Load progress changes exactly on polls 5, 9, 14, 19, … 99, 104: four of five polls make no progress.
- A productive turn moves 23–73 units (bounded by the per-turn item stock), so the average is about 14 units per poll (the reported "about 12").
- Terrain (578 bytes of SPR): 7213 units after 730 polls, 171 s of load, cancelled by the 150 s budget.
- A second run (load average 9 on 10 cores): first load poll 21.6 s after the invoke, then 766 polls and 7760 units in 150 s until the load budget cancelled it, and about 24 s of settling. The edit was never reached, so the split between load and edit of the 80,398 ms idle run is **not measured**; the edit can only start after the load, and the load is many hundred turns against a few for the edit.
- Idle turn about 2.9M guest fuel, productive turn up to 9.6M, mean about 4.5M; 0.17–0.3 s per poll.
- Raising host policy `maximumItems` to 2^20, or `turnFuel`/`turnExecutionFuel` ×64 and turn microseconds ×10, leaves the pattern unchanged.

One step is one `maintenance_step` of the guest maintenance ladder (the archive load is one rotating stage). Units are `hydration_sequence + decoded + constants`; the status denominator is always slightly above the numerator and is not a total. The unit count does not follow document size (578 B: more than 7213; 31 KB: at least 12136), so the count is dominated by schema and structure work. The Map total stays unknown because it never finished.

## Fix: one pump cycle per turn

`🔌️plugin/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`: `runtime_live_cleanup_pump_cycle` completes one whole pump cycle per turn (at most five events), and stops early when the pump waits or faults, the step is cancelled, fuel or deadline is spent, or the item or depth stock is empty. No budget, bound, stall verdict or progress report changes. (Extended by factor 1 below.) Fixture `pump-cycle-cases.json`, schema `🧬️schema/🔣️.json`, Rust law `pump_cycle_laws`, TypeScript validation `🧪️tests/🟦️.ts` (3 pass, SQLite as the independent reading).

## Expected effect of the cycle fix (derived, not measured)

- Polls per load divide by about five: Terrain about 730 to about 150, Map more than 850 (12136 units / 14) to more than 170.
- Guest work: a cycle cost 5 turns × 4.5M = 22.5M fuel, of which 5 × 2.9M is per-turn overhead. One turn costs about 2.9M + 8M = 11M, so wall time improves by at least about 2× (guest fuel bound) and at most 5× (fixed cost per turn bound).
- Terrain load of 171 s on a loaded machine becomes about 35–85 s; on the idle 80 s run the load part shrinks by the same factors. **This alone does not reach "a few seconds".**

## Factor 1: item grant (changed)

Users of `INTERACTIVE_COMPONENT`: every hub composition through `plugin_exports!`. It is plain `Copy` data; no allocation sized by its item count was found; its only serialized mention is the name in the puzzle guest-io fixture. Only the maintenance phase was raised, preparation and close keep 64.

- `🏇️mounted-owner/🦀️.rs`: `MAINTENANCE_SAFETY_ITEMS = 4096` for maintenance; test `only_the_time_sliced_maintenance_phase_batches_beyond_the_interactive_items`.
- `🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy`: `maintenance_pass_open` (64 assured items, then until the slice ends), `MAINTENANCE_PASS_SLICE_US = 8000`, six fixture rows under `passes`, a Rust law. Re-exported in `🪜️maintenance-ladder/🦀️.rs`; used by `maintenance_ladder_passes` in `🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs` with the scaled slice.
- Several pump cycles per turn: `RuntimeLiveCleanupPump.moved` (`🧯️cleanup-pumps/🦀️.rs`); `runtime_live_cleanup_cycle_open` opens a further cycle only while the last one moved items, the slice is open, nothing cancelled or yielded and grants remain, at most 32 cycles. Fixture, schema, Rust law and TypeScript validation extended (3 pass).

Why assured items: derived from the fuel figures (about 65-77k guest fuel per ms, about 95k per unit, so 1.3-1.5 ms per unit), 64 units already take about 95 ms; an 8 ms slice alone would cut a turn to about 5 units. Expected extra gain (derived): small, perhaps 1.4×, and only when the guest turn has enough remaining time for the scaled slice (remaining/16) to exceed 95 ms. The guest's remaining turn time and item grant were not observed. Time and fuel therefore limit a turn only above 64 units.

## Factor 2: output decode (cause found, not changed)

Measured:

- Sample of the Map load: `KernelPollOutput::receive_step` holds 4066 of 8457 samples of `action_invoke` (48 %). Inside it: `memmove` 32.7 % self; inclusive `SharedFrame::advance_turn` 68 %, `demands` 26.9 %, `plan_field_stage` 24.1 %.
- Idle Terrain poll: input 33 nodes (about 500 bytes), output debug rendering about 3.5 KB with 2 effects and 1 event, `Decode` phase 21 drive steps (878 of 889 polls). The receiver actions inside those steps and the decoded field count were **not measured**.
- Disassembly of the running binary, `TurnResult` slot at one nesting level: `advance_turn` closure frame 13072 bytes with a 6192 byte copy; the closure below it has a 4656 byte frame and 11 copies, 17104 bytes in total (static sizes; not every path runs). `advance_local`: 9 copies, 4768 bytes.

From the code:

1. **Planning grows with the square of the depth.** `NativeReceivingOriginal::advance` loops over receiver actions, and each iteration walks the whole selected path four times (`selected_advance_work_demand`, `demands`, `select_advance`, `plan` inside `advance_nested`). Each forwarding level below then walks its remaining subtree three times again (`NativeReceiveSlot::advance_turn`: `demands`, `select_advance`; record `advance_nested`: `plan`). `plan` of a nested field recurses into the child's `demands`. With depth D that is about 4·D + 3·D²/2 level plans for one action.
2. **Very large result types travel by value.** `NativeReceivingFailure` carries `OriginalReceivingPrimary`, eight inline optional errors and outcomes, and every level returns and rewraps `RetainedWorkPoll<_, NativeReceivingFailure>`. That this type is the 6 KB copy is inferred from the code, not measured.

Not changed: both need a change of the receiver protocol that all derives implement (a selection that answers `Nested` without quoting the child, or one quote per action passed down) or of the failure types that the custody and allocation laws observe. Neither is narrow, and neither can be validated without compiling. Recommended order: (a) forward `Nested` without the second and third walk, (b) keep the failure causes in the receiver's resident custody and return a small handle.

Measurements that settle the size of the gain: print `size_of` of `NativeReceivingFailure`, `OriginalReceivingPrimary`, `ValueError` and `RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure>` in a test; count loop iterations of `NativeReceivingOriginal::advance` and calls of record `plan` per poll. `calls / iterations` confirms the depth law, `iterations × bytes` the copy share.

## Factor 3: debug assertions (no change)

- `debug_assert` and `cfg(debug_assertions)` outside tests in the library folders of 17 hot crates: 1 (in `semio-plugin-interpreter`). The sample shows no `precondition_check` on the hot path. There is nothing measurable to gain from switching debug assertions off.
- Overflow checks are inline and cannot be counted from symbols: **unmeasured**.
- The build profile has no per-package field for either; constraint rows carry `optLevel` only, and `🧪️tests/🔣️runtime-checks.json` requires both ON for native prototype builds. Cargo itself would allow `[profile.dev.package.X] overflow-checks = false` plus a `profile.test` row. An A/B host build would settle whether that is worth a schema change.

## Still open

1. Why the reactor loop stops after its first pump was not observed inside the guest.
2. Each ladder unit step quotes demands for up to about 41 ladder positions; not changed, not measured.
3. Cold boot before the first load poll: about 23-35 s, independent of the load.
4. Command ingress of the Map `LoadDocumentArchive`: 9 pages, about 210 ms each.
5. **"A few seconds" is not reached by these changes.** Derived: polls divide by at least five, host time per poll (about 0.2 s) is unchanged, so Terrain stays in the order of tens of seconds. Factor 2 is the largest remaining lever on time per poll.

## Verification still to run

Nothing Rust was compiled (the cargo slot is not owned by this work). The guest component must be rebuilt for the changes to reach the host.

- `cargo check -p semio-plugin-runtime-instances -p semio-plugin-mounted-owner -p semio-plugin-instance-ladders -p semio-plugin-instance-close-maintenance -p semio-plugin-reactor-lifecycle`
- `cargo test -p semio-plugin-runtime-instances -- pump_cycle_laws fault_reading_laws`
- `cargo test -p semio-plugin-mounted-owner`, `cargo test -p semio-plugin-instance-ladders`
- Laws that pump the live cleanup turn by turn: `cargo test -p semio-plugin-tests-10`, `-p semio-plugin-tests-16`, `-p semio-plugin-testing-laws`, `-p semio-plugin-tests-07-3`. A test expecting exactly one pump event per call now sees several.
- Then rebuild the GIS guest component and repeat the Terrain edit.

TypeScript: cleanup-turns 3 pass. `👷️job/🚪️session/🎟️pending` with `plugin-runtime-runtime-close-budget`: 38 pass, 6 fail, the same six before and after factor 1; their assertions (fixture schema checks, envelope source checks) are outside the changed lines, but they were not run without these changes.

## Factor 2: quote cache dropped (audit)

A cache of child quotes in `NativeReceiveSlot` was prepared and is not to be applied. No reachable stale case was found: the seal-phase demand reads only its own producer, a slot's demand path refuses a foreign source identity before any kept value, and the shared record frame holds custody but no handle to the child. One quote does read shared state (`RetainedCloneBinding::close_demand_of` asks `alias_is_returnable`); it is stable while the input is borrowed. That is an argument over 31 receiver files, not a construction: a quote may read anything its receiver can reach. A cache that is correct by construction needs every receiver to declare it, or one quote per action passed down the protocol. The most it could save is about 9-13 % of host time, so it is not worth either. Measure first (sizes, receiver actions, planned children).
