# Native Storage Publication Recovery

The mounted-image and directory-partition storage adapters had stopped binding their existing, backend-specific publication owners. Restored each `publication` property to its own owner, preserving schema validation, host checks, physical geometry, command admission and the directory envelope. No receipt or capacity checks were bypassed.

The existing language-neutral publication fixture and independent Python core oracle, exercised by the cross-backend Bun test, passed: 2 tests and 17 assertions. The test verifies both complete operation tables, backend resolution from actual backing filenames, valid and invalid receipts and platform checks. The GC command itself was not rerun here.
