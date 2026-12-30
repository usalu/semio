# Live base crates after the overrun change (27 December)

## The reported `value-native-owned` failure was mine, not a broken tree
13 errors "`field_nests` missing" came from my live `check` reusing the lane of `tree2` (`p5e4dc`). `tree2` has no `field_nests` in the derive or the trait; the live tree has it in both. The same relative paths gave the same unit hashes, so a derive built for `tree2` was reused for live (inferred from that; not traced inside cargo). In a fresh lane of the live store (`.cache/b/r/m/u/l/pslow1`):
- `cargo check -p semio-framework-value-native-owned`: finished, no errors.
- its `--lib` tests: 5 passed.

Rule: one build directory per source tree.

## What was really broken in live: my own table row
`🎠️kernel/📜️history/🦀️.rs:495` declares `FRAMEWORK_FAULT_NOTICE_LABELS` with a fixed length. The `job-session.terminal-fault` row made it 130 entries under `[_; 129]`, so `semio-framework-kernel-history` did not compile from 12:44 until this repair. Fixed to 130; the crate checks.
`serve2` already has the TypeScript part of that change and not the Rust part; `3d-job-and-start.patch` is regenerated for what is missing there (table with length 127, fixture, schema), dry run clean.

## Other live errors found while checking (none from the overrun patch)
Repaired (not edited for more than two hours, nobody claimed them):

| File | Error | Repair |
| --- | --- | --- |
| `🖱️ui/🖥️host/📡️event/🦀️.rs` | `web_code_from_winit` uses `winit` on `wasm32` | gated to non-wasm like its caller |
| `♾️infinite/🌍️world/🧵️interaction/🦀️.rs:242` | `WorldInteractionId` compared with `String` | `.as_str()` |
| `🖱️ui/🌳️retained/🌳️tree/🍃️nodes/.../🦀️.rs` | frozen-column call passes 5 of 8 arguments (the two lines changed at 11:47) | restored the 8-argument call, as in the 09:13 content cache and matching the function, test and TSV |

The browser-target `tiled-map` errors are **not** in live; live `semio-framework-surface-tiled-map` checks for `wasm32-unknown-unknown` (they were `tree2` staleness).

Not repaired, half-integrated work of today (frozen table / slider / world host), and they stop `semio-renderer-wgpu-frame-job` on `wasm32-unknown-unknown`:
- `semio-ui-wgpu-events`, 6 errors: `table-pointer-route.rs:53,123` and `⌨️widget-keyboard-and-commit/🦀️.rs:72` call `as_str()` on `SurfaceId`; `:453,460` argument counts and a missing `SliderPresentation.slider`.
- `semio-os-infinite-world-host`, 3 errors: `🔄️sync-and-overlay:781`, `🎬️render:518` (`presentation` on `(u64,u64)`), `📥️snapshot-and-input:481` (`?`).

## Checked in live, native (own lane)
`semio-framework-trace`, `-job`, `-job-worker-authority`, `-kernel-history`, `semio-plugin-job` (reserved worker) and `semio-ui-wgpu-render` (draw) compile. **The frame job is still unverified** (errors above).

## The 18 job tests that fail with and without the overrun patch
Common cause, as far as visible: they fail at teardown. The messages read were "original owner retained beyond declared finite close control", `terminal_is_empty()` still false, and a close demand above the test's close policy; one construction test fails with "native receiving refusal". Not all 18 messages were read, and nothing was fixed.

- `authority::authentic_admission_tests::authentic_caller_retains_prepared_worker_before_every_posting_boundary`
- `authority::budget_tests::original_worker_job_retains_actual_step_receipt_of_its_birth_turn`
- `authority::clock_tests::a_worker_step_reads_the_clock_once_on_entry_and_once_on_exit`
- `component::microsecond_budget_tests::microsecond_exact_callback_quarantine_retains_original_session_identity`
- `component::original_construction::tests::a_failed_construction_names_its_owner_demand_and_cause`
- `component::original_session_erasure::tests::original_native_session_erasure_keeps_refused_birth_and_every_partial_return`
- `component::retained_ownership_tests::batch_session_advances_exactly_one_external_opportunity`
- `component::retained_ownership_tests::checked_out_and_worker_begin_close_transitions_report_exact_zero_release`
- `component::retained_ownership_tests::denied_original_caller_grant_keeps_exact_job_idle_before_any_step`
- `component::retained_ownership_tests::mounted_close_on_a_short_byte_grant_walks_every_named_phase_to_terminal`
- `component::retained_ownership_tests::mounted_original_cancel_alias_returns_only_to_its_still_borrowed_matching_root`
- `component::retained_ownership_tests::worker_authority_keeps_one_heap_identity_through_mounted_step_and_checkout`
- `component::retained_ownership_tests::worker_quiet_wake_sequence_exhaustion_is_permanent_and_typed`
- `component::retained_ownership_tests::worker_session_held_outcome_refuses_another_step_then_take_resume_terminal_drop_and_close_are_exact`
- `component::retained_ownership_tests::worker_session_slots_max_plus_one_exact_rejection_and_drop_pump_are_owned`
- `component::retained_ownership_tests::worker_terminal_step_raises_one_durable_wake_intent_after_its_terminal`
- `component::session_return::tests::parked_original_alias_uses_its_initiating_caller_without_slot_residue`
- `component::worker_wake_retirement::tests::worker_original_typed_wake_parked_session_keeps_original_arc_and_separate_node_release`
