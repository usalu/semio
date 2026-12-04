# Windows Tools Deadline Audit

The fleet tools stage invokes `repo tools setup all`. Its readiness schema assigns a 3,600,000 ms soft stage timeout; that supervisor budget is separate from the resource-loan deadline.

The tool-setup table declares `compiler-helpers` optional with `timeoutSeconds: 1200`. `runToolchainsSetupV1` issues a zero-request entry control from the current invocation. `prepareRepositoryCargoHelpersV1` narrows it by 1,200,000 ms. The effective remaining time is bounded by both that child request and the original invocation; the observed deadline error does not identify which bound expired. The per-step abort signal is checked before preparation but is not forwarded into that issued control.

`warmToolStepsV1` catches an optional failure and logs that the helper will be built on the first compile. Yet tracked operations record non-handled errors on the process birth before this catch. Raw `ResourceLoanDeadlineExhaustedV1` is explicitly handled in `track`, but `withWindowsCompilerLifetimeV1` wraps a failed consumer and failed final integrity recheck in an `AggregateError`. That aggregate is not the raw deadline type and latches process admission closed. Consequently this readiness attempt exits unsuccessfully despite the deferral message.

The existing contained invocation facility would prevent that latch, but its result does not prove which failure came from the optional body, mandatory integrity recheck, or physical cleanup. The native storage custody path can throw a lone failure without provenance, and a final recheck blocked by the expired loan has not verified integrity. Suppressing the aggregate, or all failures of a contained attempt, would hide potentially unresolved custody failures. No source change was made.

A safe fix requires a scoped owner-level result or typed settlement that positively distinguishes the optional primary failure from the completion of mandatory integrity and physical cleanup. All required work must use existing issued control and accepted cleanup authority, without renewing deadlines. Only a proven safely settled optional failure can be converted into a deferral; parent cancellation, original deadline and independently failed or unresolved cleanup must remain fatal. Add schema-based cases with actual issued controls for helper deadline, original deadline and cancellation, independently failed integrity/cleanup, safe ordinary optional failure, and subsequent process admission, with an independent library oracle. Correct the misleading optional log when safe deferral cannot be established.

This audit did not start a build, modify source, deploy, or start remote work.

## Owner Split Trace

The narrowed helper control is created before `withRepositoryCompilerStoreV1`, so tooling store, Windows compiler lifetime, Rust image and workspace custody all inherit it. The Windows compiler verifier closes over its actual control in `native-compiler/🪟️windows/🟦️.ts:73-75`; the Rust image close and failure aggregation are owned by `compiler/🟦️.ts:58-73`. When the child expires, the mandatory final verifier cannot simply use a fresh loan.

A possible design issues the timed helper control at its present starting point, opens the store under the already-issued parent, and borrows the child only for the optional work while the parent retains verification and cleanup. This still needs a bounded and cancellable startup path that does not cancel custody itself. Moreover, failure in a tracked helper operation latches its containing birth before parent-authority rechecks are admitted, while a contained invocation alias cannot directly reuse a control tied to its parent invocation. A scoped controlled-attempt and custody-settlement interface must bridge those facts, and prove that startup, all accepted child drainage, final verification and physical closure settle under the original parent authority. It must explicitly report a safely settled optional deadline and preserve independent failures. Existing interfaces do not provide that proof; implementing this requires more than a local Windows-only error classification.

## Cold Readiness Scope

Readiness now gives its tools setup command the schema-owned required-only warm scope. The setup owner validates that scope and omits optional warm steps before they enter custody, while retaining required steps, required tool rows, selected build backends and role arguments. Manual setup without this scope still warms optional steps. The tools stage includes the scope schema in its input digest. No remote stage was launched.

Five selection cases were checked against SQLite; the declared tool step was independently validated with Ajv. Readiness environment selection passed for the unscoped, worker and server roles and excluded other stages. Bun parsed the changed TypeScript files. The focused `repo test-file` command remained in source-snapshot capture and was cancelled to avoid a heavy build, so the suite has not been verified.

A concurrent change added generic containment around manual optional helper warming. The readiness scope does not enter that path for optional helpers. Its potential to mask independent cleanup or integrity failures remains a separate unresolved issue.

## Independent focused test execution

Ran the actual cold tool-setup test file and readiness role test file together through the repository’s Bun tool route. The command exited 0 with five passing tests, zero failures and 45 assertions. The tests execute the SQLite and Ajv comparisons and verify actual readiness environment handling for worker, server and unspecified roles. The changed source passes the scoped whitespace check. This verifies the focused behavior on the current host. The managed runner’s full source-snapshot invocation was cancelled earlier, and fleet deployment or a Windows compile has not been verified.
