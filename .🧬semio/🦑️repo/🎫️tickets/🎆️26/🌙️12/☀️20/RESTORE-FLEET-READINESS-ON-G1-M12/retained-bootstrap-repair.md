# Retained Bootstrap Repair

The front door supplies bootstrapRoot for a retained checkout, but the live healer previously ignored it. The retained g1-m03 implementation was verified by SHA-256 in the fleet blob store, and its lost test existed in local retained content. Before the repair, the ticket oracle failed because an identical held lock returned cold instead of ready.

Restored the retained-bootstrap path and its language-independent fixture test. Reuse now requires the entire held and live lock contents to match before and after the verified bootstrap lookup; a missing lock, changed package version, or a difference outside the key package plan prevents reuse. The existing per-package bootstrap verification and cancellation checks remain in use.

The independent Ajv oracle now passes four cases and the existing diagnostic oracle passes five; Node syntax checking and TypeScript parser diagnostics pass. The restored Bun/SQLite test and an end-to-end readiness run have not completed, so blocker g1-m12-1078 remains open. The already-running repo-mcp stage captured an older source tree and cannot validate this repair.

At 22:00 UTC the same-lock bootstrap path also rejected an already-aborted signal in the ticket oracle. The restored Bun test now includes the same cancellation assertion; that suite has not yet run. The live module still contained one diagnostic export and the reuse implementation when checked.

A byte-level follow-up found that two distinct invalid UTF-8 suffixes decode to the same replacement character, so the prior text comparison incorrectly reused the bootstrap. The new fixture failed before the change. The healer now compares raw lockfile bytes; the actual function agrees with the independent Ajv oracle across five cases, and the diagnostic oracle still passes nine. The Bun/SQLite suite remains pending.
