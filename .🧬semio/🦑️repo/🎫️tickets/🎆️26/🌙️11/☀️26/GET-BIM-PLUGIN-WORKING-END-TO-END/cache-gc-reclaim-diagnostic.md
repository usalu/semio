# Automatic image reclaim diagnostics

The automatic quiescent path caught native cycle failures and returned only `reclaim-failed`; the idle collector printed that reason without the failing operation. The maintenance adapter now observes inventory, detach, attach, trim, allocation and cleanup operations, retaining at most three schema-declared phase identifiers. The cache GC command displays these in both languages. Exception messages, paths, command arguments and output are never included. If an exception occurs outside an observed port operation, the diagnostic is `reclaim`.

The existing receipt, lease cleanup, cancellation checks, online-only choice, and command callback deadline are unchanged. Cancellation is checked before any diagnostic is emitted. The observer never changes the error or allows a failing observer to change the operation.

Focused managed test run `20261210T092537094Z-85170-92gl34`: three tests passed, including SQLite parity against the language-neutral operation fixture, secret omission, failure/cancellation and lease release, and the existing online-only reclaim path. Tests use synthetic ports; no image operations or collector restart were run. The first attempted test command was rejected by the safe runner because its file path lacked `./`; the corrected command passed. The full TypeScript graph was not built under current capacity constraints.
