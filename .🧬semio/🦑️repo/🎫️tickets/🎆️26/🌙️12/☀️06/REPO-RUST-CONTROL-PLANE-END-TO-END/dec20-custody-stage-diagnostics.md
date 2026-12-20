# Capacity receipt custody stages

The native receipt monitor now attaches a fixed stage to holder identity/sample, ledger transaction/identity, grant read and reservation, holder freshness, rebuild scope, revision, attachment and relock failures. It keeps the original `io::ErrorKind`; `WouldBlock` and empty observations retain the existing retry window and `InvalidData` remains a terminal custody failure. The labels contain no new row or token values. No additional attempt or weaker admission was added. Existing receipt context still identifies the grant and owner as before.

The physical-ledger Rust fixture checks a missing holder sample and revision rollback yield distinct labels and retain `InvalidData`, and that a wrapped `WouldBlock` still follows the retry policy. Focused managed run `20261220T132624784Z-91817-q6hksg` was admitted after capacity wait; failed compilation on an existing stale test field `observed_megabytes` (E0609), repaired in the claimed test file using the existing fixture. It reported one granted job and later grew the installed jobserver to ten; per-unit broker remains the scheduler. No successful test or installed rollout is asserted.

The original dashboard test run `20261220T132212983Z-84976-xy6syc` reported `Custody(InvalidData)` without a stage; no `error[E...]` appeared in the bounded output scan. Its exact old cause cannot be reconstructed from the new diagnostic.

The focused retry `20261220T132758374Z-94360-bxk7t7` stopped before selecting test targets because a concurrently changing replica-verbs manifest inherits `libc` missing from workspace dependencies. Its frontend started background promotion PID 94427. Neither focused run passed; no further retry was started against the torn workspace.

After the replica manifest correction, focused run `20261220T132924565Z-96818-z134w2` completed successfully: one physical custody diagnostic test passed, 59 filtered out. Compile finished in 2m24s under normal admission. This is a local test, not an installed release or native Windows/Linux qualification.
