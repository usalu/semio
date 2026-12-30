# Fresh reclaim audit

At 2026-12-27 06:55 UTC `repo cache gc --dry-run --json` reported 0 compiler temporary files, 0 stale unit hashes or idle incremental sessions, 0 stale ticket target directories, and 0 lane or incremental sets eligible in those initial checks. It did not complete: the implementation entry was blocked by a promotion in flight and memory capacity; the request was cancelled (exit 130). Zero is bounded only to the initial reported categories, not a complete cache reclamation total. No deletion was performed.

No independently verified alternate local volume or supported cache placement operation was established in this audit. The incomplete preview cannot justify a collection or relocation. A fresh complete repo-managed dry-run after the existing promotion and capacity queue clear is necessary to bound the remaining categories; do not infer eligible bytes from aggregate cache size.
