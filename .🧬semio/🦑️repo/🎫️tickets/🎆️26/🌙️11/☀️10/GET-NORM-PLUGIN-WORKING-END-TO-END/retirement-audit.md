# Observed Cancellation Retirement Audit

The observed close follows admission, transfer, admission reconciliation and closure, owned take, transfer reconciliation and closure, observed reconciliation, owned consumer, armed reset, and owned release. The demand selection in `evaluation-work/🦀️.rs:223–266` follows the same order.

`evaluation-work/🛑️cancellation.rs:59–60` explicitly returns `Blocked` when the observed reconciliation post does not satisfy `observed_reconciled()` (`evaluation-work/🦀️.rs:194–197`). `evaluation-work/🦀️.rs:761–764` has the same guard during release. Static inspection did not establish whether the receipt invariants guarantee this predicate after a genuine admission; the native cancellation test must verify it. No build was run.

## Test Interface Audit

`OriginalDomainReservation`, `NormEvaluationRead`, and `semio_plugin::artifact_app_laws` have public definitions or re-exports. The cancellation test matches the declared argument and tuple signatures of `advance_registered_typed_operation_within`, `retire_fixture_owned`, and `dispatch_operation_cancellation`; `PluginLifecycleFailure::plain_refusal` is public. No additional source-proven compile blocker was found in the checked interfaces. No build was run.
