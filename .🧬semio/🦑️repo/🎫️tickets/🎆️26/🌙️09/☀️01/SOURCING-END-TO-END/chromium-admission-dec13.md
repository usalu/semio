# Chromium Tool Admission

The managed installer compiled more than 563 artifact messages and then failed in repo-cli because Chromium verification called `.expect()` on `Plan.admission`, whose current type is a concrete `ToolAdmission`. The obsolete unwrap was removed; the same admission still owns the scoped, cancellable probe.

The existing neutral tool-admission opt-in law passed one test / six assertions. The scoped `repo limits` check reports the already-known unrelated missing cfg(test) replica-verify source. Rust compilation remains pending in the next managed installer.
