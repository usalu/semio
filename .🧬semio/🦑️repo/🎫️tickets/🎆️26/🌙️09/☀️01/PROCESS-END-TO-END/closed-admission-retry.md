# Closed admission and build retry

The canonical run 20261228T102612440Z-28045-f28toy failed in dependency admission, then spent about 52 minutes rebuilding and verifying a graph before retrying against the already closed Original. `runThroughBreaksV1` replanned every non-stale failed attempt without checking whether the issued process still admitted work. The Original closes on the first tracked failure; a later refusal is a consequence, and its settlement restores the original typed failure.

The retry boundary now probes the actual RepoScript Original before graph replanning and after asynchronous replan and delay boundaries. It never creates or reopens an Original. Unclosed recoverable caller answers continue through the existing fingerprint and attempt policy. Source planning and verification remain unchanged.

The language-neutral fixture `closed-admission.json` covers closed and open authority; the test uses real process issuance and an independent SQLite decision oracle. Before the guard, the closed case performed one unwanted graph read and failed. Afterward the closed case preserves the same first failure with zero graph reads, and the recoverable case replans a changed fingerprint and succeeds on the second attempt. The adjacent load-retry test also passed. Validation used `repo tools exec --light bun -- test` for both test files; no build or live process/cache operation was requested.

The existing `attempt-admission.test.ts` imports a missing `perAttemptExecuteV1` export, so it was not used as evidence for this change.


## Attempt-admission test comparison

On the live source, `attempt-admission.test.ts` still imports the absent `perAttemptExecuteV1` export. The focused `repo tools exec --light bun -- test` run fails at module load with `Export named perAttemptExecuteV1 not found`; no test cases execute.

Its fixture expects ordinary tracked `Error` failures to be contained per attempt: one or two such failures leave the original open and allow subsequent successful attempts; the exhaustion case expects the third ordinary error. The current `RepoScript` instead issues each command control directly under the same Original, and `withIssuedResourceOperationV1` closes that Original on the first ordinary failure. The retry admission check refuses subsequent planning and process settlement preserves the first error. `withContainedIssuedResourceControlV1` exists, but the live run path does not use it; substituting it in the test would exercise a different contract. `CallerAnswerV1` is recoverable, but changing the fixture errors to that type would change the behaviors under test. The test is therefore left pending unchanged; its old expectations require an explicit contract decision, not a test-only migration.
