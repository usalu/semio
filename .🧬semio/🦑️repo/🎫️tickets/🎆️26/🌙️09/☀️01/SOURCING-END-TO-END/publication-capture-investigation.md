# Publication Capture Investigation

The ticket's `sourcing-issued-capture.test.ts` exercises a historical candidate patch, not the current publication API. That patch adds `onPublished` to `stageOwnedArtifactsV1`; production returns `Promise<void>` and exposes no such callback. Its zero calls therefore do not establish a production failure.

The current browser-completion implementation holds the owned model, browser artifact, and byte receipt together with `retainFileDigests`, verifies the receipt against the retained file names, digests and sizes, compares the retained model evidence, rechecks the group, publishes the completion and reads and rechecks it, then rechecks the group again. This is a different proof architecture from returning the source capture rows, and prevents accepting a concurrent replacement as the held publication. `completion/🧪️tests/🟦️.test.ts` exercises publication ordering, receipt rejection, and model and cut binding; the browser receipt verifier has separate tests.

The obsolete candidate fixture should not be treated as a test of the production contract or repaired by restoring `onPublished`. No production code was changed in this investigation. The historical fixture's disposition belongs with the broader draft-patch triage.

## Reusable Completion

The reusable completion reader now returns a miss only when its preliminary completion-file lookup reports ENOENT. Emitter mismatch, invalid evidence, and errors from the consumer propagate. Updated its extracted implementation harness and language-independent fixture to exercise this contract; its SQLite oracle agrees. The isolated completion test directory produced 11 passes and 4 failures. The remaining failures are unrelated stale test surfaces: group-routing and completion-group fixtures contain release/profile fields absent from their schemas and current prototype-only reader; prototype-completion references the removed `withPreparedPrototypeProjectionV1`; factory-consumer omits the current delegated reader from its extracted harness. No production regression was established by these failures.

## Factory and Prototype Consumers

The factory consumer harness now extracts the delegated current reader; its focused test passes all mutation cases. The prototype projection test still fails: its projection function is absent from the repository. The current reader does not pass the prototype selection to target resolution or perform that test's descriptor and app-roster checks. No equivalent replacement was found, so deleting those checks or substituting a mock would hide a possible runtime regression. The test remains unchanged for follow-up.
