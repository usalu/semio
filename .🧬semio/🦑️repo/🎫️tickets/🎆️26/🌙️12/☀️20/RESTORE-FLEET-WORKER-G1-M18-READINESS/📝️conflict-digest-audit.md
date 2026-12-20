# Preserved Conflict Digest Audit

On 2026-12-20, a read-only audit of the saved `.cache/f/conflicts.json` index examined all 469 rows whose losing origin is g1-m18. The index is bounded to 1,000 total rows and its modification timestamp is 2026-12-20 14:37:49 UTC, so it is not a complete or current inventory. For those 469 rows, all 452 distinct losing-content blobs existed at their shared-store paths and matched both their recorded SHA-256 digests and recorded byte counts. No blobs, conflict notices, or live files were modified.

This verifies the bytes in that bounded historical index, not the semantic integration of those edits, the state of later conflicts, or all user data. The separate current conflicts command and the remaining lost-file inventory still need to be checked as the replica catches up.
