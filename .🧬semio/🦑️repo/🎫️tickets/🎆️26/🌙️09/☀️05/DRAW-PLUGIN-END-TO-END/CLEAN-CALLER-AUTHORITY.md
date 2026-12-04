# Clean Caller Authority

The root command issues the closed workspace capability {workspaceRoot} for clean. Dependency-preservation retirement opens the leases partition before it can determine whether any preservation is present. On macOS, the partition opener preflights inactive publication using the issued control; its workspace check incorrectly demanded a native build or service principal and rejected the genuine workspace principal. This preflight is required by the existing cache opener and can recover an obsolete publication; skipping it would bypass its safety protocol.

The repository-root projection now accepts the exact closed workspace capability with an absolute normalized root. It does not create native grants: native execution still uses the separate native authority validator. Existing workspace containment, issued-control checks, and retirement safeguards remain in place.

Regression: the caller-root fixture and SQLite projection first failed on the workspace principal before the fix. After the fix, the lightweight Bun caller-root test passes 3 tests and 18 assertions, including a real issued workspace control reaching publication preflight, a foreign workspace rejection by the existing containment rule, and refusal of native authority. No actual clean or build was run.
