# Historical Digests in Recovery Indexes and Files

Read-only checks of the two preserved Git index backups inspected 12 available staged entries at the affected paths; all referenced blobs were readable and none matched the 18 unresolved digests. The current index had six available staged entries at those paths; all blobs were readable and none matched. Git optional locks, fsmonitor and lazy fetch were disabled. This checks only staged entries, not all Git objects or later equivalent content.

A separate bounded-memory SHA-256 scan read all 491 non-manifest regular files currently under `.cache/f/lost`, including four nested files and five files directly in the lost root, totalling 274,118,871 bytes. None matched the 18 digests and no read error was reported. Entries can change concurrently, and the scan does not establish that the work was lost or that all possible stores were searched. The recovery guard remained active.

A deeper, read-only reachable-history search was submitted using `🧪️full-history-audit.py`, with no per-path commit-count limit, optional locks and lazy fetch disabled, and bounded subprocess timeouts. Its command session 57156 is waiting for machine capacity. Poll that handle rather than starting a duplicate. Missing Git blobs and timed-out history paths must remain unresolved.

The full reachable-history search completed exit 0 across 15 paths and reported no exact matches and no history-query timeouts. Its per-blob lookup silently skips unavailable blobs, so the empty incomplete list does not prove that every blob was readable. It searches only commits reachable from local refs and cannot rule out unreachable objects, other machines or semantically equivalent content. All 18 recorded digests remain unresolved.
