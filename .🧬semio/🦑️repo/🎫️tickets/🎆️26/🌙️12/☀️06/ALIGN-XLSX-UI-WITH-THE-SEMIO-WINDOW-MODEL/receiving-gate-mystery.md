# Receiving gate mystery (2026-12-08)

Status: no unnamed `Ok(false)` exists in the source; the live log cannot be explained by the code as written, so the next live run is made conclusive (exit traces, slot dump). The plan layer is proven innocent for the live numbers. No second defect was found in code.

## 1. Audit of `original_receiving_outcome_exact`

Every `Ok(false)` of the function (16 exits) noted a gate before returning. Not possible by code: an early exit, a `?` of an `Ok(false)`, or a bare `result` of `run_scoped_on_caller` (that returns `Result<(),_>`, its failure is `result?` or the `scope-body-no-outcome` gate). `Err` exits are not `Ok(false)`, so the wrapper never prints its line for them. `note_silent_gate` keeps the first gate since `clear_silent_gate`; nothing runs between the inner return and the wrapper's note, so the slot cannot be cleared in between. The wrapper (`with_native_receiving_adaptive_work`) is the only caller on this path and the only definition of both functions exists (grep over the whole tree).

Not disproven but not supported either: a second copy of the crate. The 16 inner names occur twice in the wasm (about 1.8 MB apart, the same 416 B layout) and the wrapper's only once: that is the generic `original_receiving_outcome_exact<T>` instantiated in two codegen units (two `T`), whose literals are not merged. `SILENT_GATE` is one thread-local of the non-generic `StepContext::note_silent_gate`, so every copy writes the same slot.

Facts read from the log: the gate line is printed by the reactor only on `more-work` turns (109 lines) and the wrapper line on every unit (about 4500). The gate text is the first gate since the last clear (clear happens only in that trace branch), so it names the first refusal of the whole stretch, which is the wrapper's. The stall wait text "the original receiving scope was not admitted for this turn" is also the last recorded wait, so it can be stale.

## 2. The plan layer, native law

Law `the_live_whole_grant_quote_under_a_held_scope_is_planned_for_every_held_stock` (`📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/{🦀️.rs,🔣️.json}`): grant 64 items, 1 MiB copy, 16 MiB capacity, 1 MiB release, depth 64, work 24,999,995 under fuel 50,000,000, held scope 2 items and 211 bytes, held work in {0, 1, 100, 4096, 24,999,995, 49,999,989}, held capacity in {0, 2 KiB, 16 MiB}, held release in {0, 2 KiB, 1 MiB}, soft quote and work-exact quote (the wrapper uses work-exact). Result: every combination yields a ready plan with items and work above zero. So `no-plan` and `plan-not-ready` are not what refuses live.

## 3. Instrumentation for the next live run (cost: nothing with diagnostics off)

- `original_receiving_outcome_exact` is now a thin wrapper over `original_receiving_outcome_body`; under `runtime_diagnostics_enabled()` it prints exactly one line per call: `[TRACE] receiving exit=<gate or receiving:ran or receiving:error> admitted=<Some(bool)|None> exact quote quantum plan_quantum wanted ready recovering_pending owner_loaned existing floor`. `Ok(true)` is `receiving:ran`. All 16 refusals go through `ReceivingExit::refuse`, which notes the gate and records the name.
- The wrapper's `adaptive-not-admitted` line now starts with `slot-before=[...]`, the gate slot as it found it.

How to read it: `exit=receiving:ran` together with an `adaptive-not-admitted` line means the wrapper is not seeing the inner result (impossible by code, would point to a stale or different wasm). A named exit names the defect. `slot-before=[gate=none]` with a named exit means the slot was cleared inside the inner function. A missing exit line next to a wrapper line means the wrapper's `Ok(false)` was produced by another function.

## 4. Tree origin

The press route of the navigator tree passes natively (`worksheet_lifecycle_commands_pressed_on_the_navigator_settle_under_the_interactive_grant`, all four windows mounted). The harness does not mount a sheet selection interaction for the tree, so the capture the coordinator names (selection, rename draft target) is untested natively; not changed here.

## Files changed
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs` (exit trace, body split)
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs` (wrapper slot dump)
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/{🦀️.rs,🔣️.json}` (new law and numbers)

## Results (exact)
See the end of this file (appended when the runs finish).

- `semio-framework-job-return-budget`: `test result: ok. 14 passed` / `3 passed` / `10 passed` (scope-quote, incl. the new law) / `6 passed` ...; 0 failed.
- `semio-framework-job-context --features testkit`: every suite `ok`, 0 failed (largest: `25 passed`, `17 passed`, `9 passed`); the earlier `law_3` failure did not reproduce.
- Base `editor_laws`: `test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 31.66s`
- `semio-plugin-instance-typed-ops --lib`: `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
