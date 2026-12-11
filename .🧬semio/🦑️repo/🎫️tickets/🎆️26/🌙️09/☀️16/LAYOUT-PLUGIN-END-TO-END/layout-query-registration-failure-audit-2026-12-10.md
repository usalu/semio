# Layout Query Registration Failure Audit

The pair admission allocation and body transfer paths now call `OriginalTurnFailure::debit_original`, retaining the original error alongside a failed retained-progress debit.

The native pair construction path remains incomplete. It calls `OriginalNativeReceivingOutcome::into_result` before settling its child work; a Source refusal can therefore discard the child result and its progress. The child conversion also discards `NativeConstructionStepFailure::receipt_refusal` whenever a primary exists. A native Source outcome may own independent Source, operation, context and receipt failures, and the child may itself own a typed primary and receipt failure. Flattening these into the current turn error fields cannot retain every combination. A complete fix requires a paid, Source-owned composite outcome with explicit settlement and retirement, or a framework primary that owns both complete outcomes.

Pinned nightly rustfmt parsed pair-admission.rs on 2026-12-10; `--check` returned 1 for formatting differences. No full Rust typecheck or runtime test was run.
