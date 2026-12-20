# Missing Recovery Child Test Audit

The receiver-protocol crate mounts `♻️retirement/🧪️tests/recovery-child.rs` under `#[cfg(test)]`, but the file is absent in the live tree, the inspected source cuts and lost sweep, and every accessible Git revision for that exact path. A path-history scan of the retirement test directory found only `🦀️.rs`, recovery/cleanup JSON and TypeScript laws, and related fixtures; no prior name for a separate Rust child harness was found.

The same protocol crate already mounts the real `🏭️construction/📦️effect/🧪️tests/retained-outcome.rs`. Its `receiving_child_recovery_slot_fences_and_pays_each_handoff` covers the child recovery slot, foreign Work/recipient fencing, paid admissions, transfers, takes, and reset. `bound_handoff_retires_genuine_typed_failure_after_cancellation` tests a genuine typed failure through cancellation and handoff. The separately mounted decode-retirement `🧪️tests/🦀️.rs` contains `retirement_recovery_preserves_callback_origin_work_and_complete_child_role`, driven by `recovery.json`; it tests both allocation and retirement frames, original versus foreign receipt, one child invocation, cancellation, work and typed failure preservation. The companion `recovery.test.ts` validates the language-neutral cases with SQLite as an independent oracle. These tests are complementary; this inspection does not establish that each fixture phase is exercised by the protocol child suite.

Smallest correction: remove the never-backed second test-module mount and retain both existing real suites. If a distinct child-level law for every `recovery.json` case is required, add a new protocol-owned test module rather than an empty file: drive actual `NativeReceivingChild`/`NativeReceivingRecoverySlot` with the existing admitted `Bank` and effect authority helpers, inject an interrupted grant/effect/receipt and settled finish, assert original-versus-foreign rejection, one semantic child invocation, no new capacity, and whole typed result, then compare the results with the existing JSON and SQLite oracle. Share helpers with `retained-outcome.rs` rather than copying the implementation. Such a harness would require a focused governed Rust test; no compiler-heavy work was started during this audit.

The dangling, never-backed test module mount has now been removed; the protocol crate still mounts the existing retained-outcome suite. The protocol source and manifest pass `repo limits`. The JSON/SQLite recovery law passes (1 test, 12 assertions). After the active native builds finish, run the focused managed selectors:

```sh
repo test-rust semio_framework_value_native_receiver_protocol::retained_outcome_tests::receiving_child_recovery_slot_fences_and_pays_each_handoff semio_framework_value_native_receiver_protocol::retained_outcome_tests::bound_handoff_retires_genuine_typed_failure_after_cancellation
repo test-rust semio_framework_value_native_decoding_tests::retirement_tests::retirement_recovery_preserves_callback_origin_work_and_complete_child_role
```

These Rust tests have not yet been run in this session.
