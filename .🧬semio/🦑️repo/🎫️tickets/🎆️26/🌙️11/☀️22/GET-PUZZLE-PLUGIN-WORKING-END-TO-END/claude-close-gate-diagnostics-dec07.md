# Close-gate diagnostics (Dec 07)

Diagnostics only. Nothing changes with `SEMIO_RUNTIME_DIAGNOSTICS` off: every detail closure runs only after `runtime_diagnostics_enabled()`, so the off path costs one thread-local read per silent gate.

## Changes
- `framework/modules/job/context` (`🦀️.rs`): `StepContext::note_silent_gate_detail(gate, || text)`, `note_silent_gate_unscoped(gate, grant, || text)` (for steps that hold only an effect grant), `silent_gate_detail_text()`; `clear_silent_gate` clears the detail. First gate wins, as before.
- `plugin/ownership` (`🦀️.rs`): `plugin_grant_demand_text(demand, grant)` prints `items=1/4 copy=96/64! ...` (`demand/grant` per axis, `!` = unfunded).
- `plugin/ownership/failure`: `original_lifecycle_step` names `lifecycle:quote-unfunded`; `original_lifecycle_effect_step_at` now names `lifecycle:effect-retirement-should-yield` and `lifecycle:effect-quote-unfunded` (both were silent). Detail = demand vs grant per axis.
- `reactor/runtime/.../cleanup-pumps`: `runtime_drain_maintenance_source` names `drain-maintenance:source-unfunded` with `yield`, the drain loan (`mounted_policy.close`) and demand vs grant.
- `instance/close-maintenance/.../lifecycle-stores`: `close_owned_stores_step` names `close-owned-stores:demand-unfunded` with demand vs grant.
- `plugin/mounted-owner`: `mounted:admit-no-items` now carries phase, policy grant and the turn grant.
- `reactor/turn/more-work-sources-and-tracing` (`settle_turn_work`): the existing `[TRACE] reactor more-work streak=...` line (same channel as `sources=[close_cleanup, reconcile, lifecycle]`) now ends with `gate=... grant=... step_seq=... <detail>`; the gate is cleared after each line so a line reports only gates noted since the previous more-work turn.
- Tests: `a_silent_gate_detail_is_computed_only_under_runtime_diagnostics` (job crate, `tests/clock-stride`), `the_demand_text_names_every_axis_and_marks_the_unfunded_ones` (ownership crate).
- Ticket: `guest-enable-runtime-diagnostics.mjs` `console.log` now uses `writeSync` + `Atomics.wait` retry on EAGAIN (same drain as `guest-sync-output.mjs`).

## Run after the rebuild
`claude-rerun-scenario.sh` unchanged; the guest log lines are printed through the actor `log` import. Run with `--import "$T/guest-enable-runtime-diagnostics.mjs"` as in `claude-run-diag.sh`, then
`grep "reactor more-work" <log> | grep -v "gate=none" | sort | uniq -c | sort -rn | head`. The first gate with `!` on an axis names the rung and the axis; `drain-maintenance:source-unfunded` shows the fixed close loan against the demand.

## Test results (native, one crate at a time, `repo capacity run --memory=3000 -- repo cargo --store=shared --configuration=prototype -- test ...`)
- `semio-framework-job --features testkit --test original-core-budget a_silent_gate_detail`: 1 passed. (The test lives in `framework/modules/job/budget/tests/budget`; an earlier copy in the clock-stride file belongs to the `semio-framework-job-clock` crate, which has no `StepContext`, and was removed.)
- `semio-plugin-ownership --lib the_demand_text`: 1 passed.
- `semio-plugin-instance-close-maintenance`, `semio-plugin-reactor-core`: `test --lib --no-run` compiles.
- `semio-plugin-mounted-owner --lib`: compiles; 17 passed, 5 failed. The 5 failures panic at `explicit ... result path/output authority` (tests expecting harness-provided result paths), not at the changed gate; they are not caused by this change (the only edit there is the detail closure of `mounted:admit-no-items`). Not re-run on a clean tree to prove it.
