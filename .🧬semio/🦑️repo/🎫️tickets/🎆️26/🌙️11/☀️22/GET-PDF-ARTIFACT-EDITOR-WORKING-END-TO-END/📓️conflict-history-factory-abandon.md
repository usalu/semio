# Conflict history edits: "factory child abandoned original source, ticket or reply"

## Symptom

`conflict_history_edits_end_to_end` (pdf14 and the other PDF editor variants, crate `semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests`, macro `history_edit_acceptance_law!`) panicked in `FactoryChildSlot::drop` (`🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/🚼️construction/🦀️.rs`). The 8 `history_edits_end_to_end` variants passed.

## Root cause (not the livelock fix)

The backtrace (run3) is: `acceptance_cascade_edit` -> `acceptance_pump` -> `TimeTravelCtx::retire_step` -> `TimeTravelStoreState::original_retirement_step_with_control` -> drop glue of `Option<FactoryAuthority>`. The framework livelock changes (`reclaim_ready_slot`, `drain_failed_command_sources`, `command_turn_is_quiet`) are not on the stack.

In `original_retirement_step_with_control` (`⏪️time-travel/♻️retirement/🦀️.rs`) the final issuer stage did

`if let Some(factory)=self.discarded_factory.take(){self.discarded_factory_close=Some(FactoryAuthority::new(factory));...}`

That assignment drops the previous `discarded_factory_close`. `discarded_factory` is re-adopted at several places (`discard`, `rebuild`, `adopt_discard_issuer`, the replay `staged`/`kind` paths in `🗄️store-state/🦀️.rs`: `if self.discarded_factory.is_none(){...=Some(..)}`) whenever a new edit stages a mutation. A conflict history edit stages new mutations while the previous issuer close is still mid-flight (the close spans several turns under the retained grant). The next retirement step therefore found `discarded_factory = Some` and `discarded_factory_close = Some(non-terminal)`, and overwrote the unsettled authority: its `FactoryChildSlot` was dropped holding its original source, ticket or reply.

## Fix

`⏪️time-travel/♻️retirement/🦀️.rs`:

- The issuer is taken into a new `FactoryAuthority` only when no close is in flight (`discarded_factory_close.is_none()`).
- `original_retirement_demands` quotes an in-flight close before it quotes a waiting `discarded_factory`, so the step that runs (the close step) is the step that is paid.

The re-adopted issuer stays queued until the in-flight close settles through the normal factory protocol; nothing is dropped unsettled.

Also fixed a transient break of another agent: `semio-plugin-instance-render` `Cargo.toml` lacked `semio-plugin-window-config-original`, which `🏷️reserved-jobs/🦀️.rs` uses.

## Verification

See the bottom of this file.

Run (crate `semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests`, filter `history_edits_end_to_end`): 16 passed, 0 failed (all 8 editors: pdf14, pdf14a, pdf14x, pdf17, pdf17a, pdf17e, pdf17h and the remaining variants, both the plain and the `conflict_` sweep), 843 s.

`semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests`, run separately: `mounted_pdf_shell_commands_settle_in_bounded_turns_however_many_precede_them` ok, `mounted_pdf_refused_commands_leave_no_spinning_lane_for_the_next_command` ok.

A wasm rebuild is needed for the browser to pick up the time-travel retirement change (framework Rust).
