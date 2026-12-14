# WASM Commit Hook Review

This corrects the earlier review's statement about publication hooks: the lower `ArtifactPublicationOptions.beforeCommit` already existed. The repository wrapper now forwards it and checks its own body control after the callback. The lower publisher takes the destination's exclusive writer when a hook is supplied, including for immutable and identical publications. It invokes the hook for identical reuse, before in-place replacement, and before directory rename attempts. The WASM caller forwards the produced package recheck, and no new Cargo writer acquisition occurs inside that callback.

The WASM ordering fixture uses a fake publication callback; lower publisher tests exercise the guard directly. Neither alone proves the repository wrapper forwards the hook through an actual paid destination or checks cancellation after the hook. A focused wrapper integration test should cover initial publication, changed in-place replacement and identical reuse, refusal preserving old bytes, and cancellation at the hook. Rechecking retained deferred blobs does not prove live source freshness or cover observations omitted by admission.

Review was read-only; no builds were run.

## Verification

The existing low-level publisher supports a commit check under its destination writer. The repository wrapper now forwards the Surface package recheck to that hook and verifies its own publication control again after the callback, before replacement. The validator still checks after the package consumer and after publication. The callback runs on an identical generation as well as a replacement. This checks exact package files and the selected deferred-source witness. Automatic freshness for every build input remains a separate requirement.

The language-neutral fixture failed at the missing hook in `20261212T222953871Z-33896-dq4i5x` and passed all four cases against an independent SQLite result in `20261212T223330057Z-36151-ds1emw`. The focused filesystem run `20261212T223330064Z-36152-5uz0bv` exercised the wrapper and underlying replacement logic through staged temporary files. Late source drift and cancellation preserved the previous bytes and marker. The successful case replaced the bytes once. TypeScript parsing of all changed entry points and tests passed in `20261212T223330057Z-36150-f8xgv8`. The added repository integration suite covers initial publication, identical bytes, replacement and cancellation through a real issued destination. That full suite remains unrun while the mounted dependency store is timing out.
