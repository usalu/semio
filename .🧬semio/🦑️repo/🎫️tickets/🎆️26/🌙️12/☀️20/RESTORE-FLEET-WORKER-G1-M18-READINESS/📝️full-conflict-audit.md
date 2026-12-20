# Full Listed Local Conflict Audit

On 2026-12-20, `repo replica conflicts --loser g1-m18 --json` returned 790 entries. A read-only audit checked the content-addressed shared-store blob for every listed losing digest: all 790 rows, representing 761 distinct blobs, matched their recorded SHA-256 digest and byte count. No missing or mismatched blobs were found in this returned set. The temporary digest-only input to the audit was removed after the process completed.

This verifies preservation of the listed bytes at the time of the audit. It does not show that the intent of each edit is represented in the current worktree, prove that the conflicts command lists every kind of lost file, or establish that a later conflict cannot arise. Do not acknowledge or restore the notices without reconciliation against the converged tree.
