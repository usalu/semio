# Example Effect Custody Audit

The fresh `link-cad-handoff-dedicated-current.log` reports commands lanes 14/15. The remaining test reached its terminal page without a fault and then found no `LoadDocument` in the settlement receipt. The first loop iteration is `CAD_EXAMPLE_FOREST_LEFT`, actor `fixture`, instance 7; the log does not print the effects returned during dispatch.

`dispatch_original_fixture_command` returns an `InvocationResult` from `drive_typed`. The test discards this result immediately with `.await.expect(...)`. Its subsequent `settle_registered_typed_operation` starts a new receipt and gathers effects from `take_typed_operation_effect` and reserved commit outcomes. It does not retrieve the already returned invocation result. The generic contract driver in `🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🏃️contract-app-drivers/🦀️.rs` retains the dispatch result and extends its `requested_effects` with settlement effects. This is the established custody pattern.

`set_active_example::handle` constructs the whole-document `LoadDocument` as `Emit.effects` and returns it alongside a config mutation. The strongest source-level explanation is therefore that the fixture discards the dispatch result carrying that effect. Capture `InvocationResult`, combine its `requested_effects` with the later receipt, and preserve the exactly-one-load assertion. Confirm the returned contents in a rerun: the current log does not independently establish which channel carried the missing effect, so product correctness is not yet a verdict.

No edits or builds were made in this audit.
