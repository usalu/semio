# dispatch_header_step: retry of a failed first admission (2026-12-15)

Status: source fix and unit test written, NOT compiled or run (repo binary stale; host memory warden killed direct cargo).

## Root cause
`dispatch_header_step` (reactor/context/call/receipt/lib) rejects a non-cleanup dispatch whenever `failure_origin`/`value_fault` is set. When a first attempt's producer fails, the Err arm records `value_fault` + `failure_origin` and then publishes the failure receipt; if that publication yields (`publish_original_escrow` / `complete_header_step` return `Ok(None)`), the fault, origin and prepared receipt (prepared==15, loan_ready==0) stay. The host retries the same admission (same wire) and hits the gate: invalid, cascading to "operation dispatch cannot restart semantics or birth a cleanup Source".

## Fix
- `OriginalActorGuestEntry::resumes_failed_admission(kind,input,wire)`: true only for AdmitActorInput with prepared==15, no loan, value_fault set (no other fault/retirement/input identity), same pending wire, and an unaccepted origin of the same kind/entry/cause/operation/generation.
- Gate: `!resume && (origin/fault present)`. Body: on resume the producer is skipped, the existing origin is reused (original failed epoch in the receipt reference), fault/origin are not re-captured or re-paid, and publication continues. A duplicate (loan issued, other wire, other operation, cleanup mode) is still refused.

## Test
`a_retried_admission_after_a_yielded_failed_first_attempt_resumes_its_origin` in receipt/tests (crate semio-plugin-reactor-context). It searches funding levels for a yielded failed first attempt, then checks predicate negatives, refused other wire, resumed retry without producer, same origin reference, and refused duplicate afterwards.

Run: `repo test-rust semio-plugin-reactor-context::a_retried_admission_after_a_yielded_failed_first_attempt_resumes_its_origin`
