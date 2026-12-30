# Detached archive ownership

The detached archive reader checks both native instance and parent document identity before and after the read, forwards cancellation, and rechecks the host owner on successful and rejected reads. A current failure is propagated; a cancelled or retired owner produces no archive. Missing native capabilities retain their existing error. The two detached export calls supply their existing task signal and host-owner predicate.

The neutral JSON fixture covers twelve ownership, cancellation and fault scenarios, with expected outcomes independently evaluated in SQLite; the current errors are also checked by identity. The focused Bun tests were red before the change and green afterward: six tests, 34 assertions. No scope-local test directory was present. No heavy build was run.

The three attached archive reader calls are outside this change. A concurrent change to those calls was reported to the coordinating agent for independent verification.

The shared archive owner now supplies the missing exact comparison used by natural-file custody. It compares all canonical fields without flattening the archive and yields every MiB for cancellation. The comparator tests were red for the missing export, then passed both canonical-byte-oracle and mid-comparison cancellation cases. The natural-scope Vitest suite passed all 57 tests across two files.
