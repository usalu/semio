# Scoped check-page authority qualification

The captured `ScopedPageWriteAuthority` now wraps the funded retained-host page admission. It requires the exact captured instance, document, command operation and generation, canonical revision, worker operation and generation, and donor document and operation before delegating. Mismatch returns an error without moving the donor or issuing a receiver. The lower host retains its own queue, funding, cancellation and epoch checks.

The neutral schema and fixture cover exact donor and three mismatches. Ajv 2020 and an independent equality oracle accepted the fixture (four cases) through the Node REPL. The focused `repo test-file` invocation did not return after more than one minute and was terminated; the standalone test file is retained for a repo-managed run. The native regression was authored for donor mismatch, context mismatch, worker mismatch and an exact identity with insufficient funding, checking retained donor and empty queue. It was not compiled or run because the native build was reserved. The success path, cancellation/withdrawal through this wrapper, mounted guest producer, durable document-head custody and 2,001-result reopen remain unproven.

Files: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📄️scoped-page-authority.rs`, `📄️scoped-page-authority-test.rs`, `scoped-page-qualification.schema.json`, `scoped-page-qualification.json` in the same directory; `scoped-page-qualification.test.mjs` in this ticket.

The standalone Ajv and independent equality fixture also passed through the repository tool route in 20261229T121234057Z-99843-0zitec. This exercised the four authored neutral cases.

## Funded admission and withdrawal regression

The native authority regression now exercises the real request registry with a matching captured command, worker and donor, a funded issuance, exact queued withdrawal, and receiver disconnection and retirement. It checks that the donor moves only upon admission and that withdrawal leaves the outbound queue empty. This test is authored but has not been compiled or run under the frozen build hold. The withdrawn effect remains test-owned; the regression does not prove a production retirement workflow or an in-flight cancellation.

The actual validation command still returns an inline config mutation. The diagnostic writer borrows an unmounted draft and buffer and exposes an offer, not an already retained request donor. There is no owning validation actor to which this step can safely be attached without implementing the retained incremental validation job, paid donor construction and receiver lifecycle. No grant was enabled and normal Checks behavior remains unchanged. Document-head root enrollment, crash recovery and reopen also remain missing.
