# Native Reclaim Failure Diagnostics

The observed sealed reclaim child returned the existing skipped/reclaim-failed receipt; the earlier run did not retain an internal operation or error classification, so its exact failing operation remains unknown. No subsequent live reclaim was run.

The exclusive reclaim cycle now reports failed port operations as bounded JSON on stderr: inventory, detach, attach, trim, allocation and cleanup variants. Classification is restricted to command exit, command signal, busy, no space or generic error; a bounded numeric exit status is included when available. It does not emit exception text, command arguments, output, paths, or credentials. The existing receipt, pressure checks, custody, cancellation, and cleanup remain unchanged.

Neutral cases were independently evaluated with SQLite; focused tests also exercise a failed operation, error identity preservation, redaction, and the unchanged enclosing receipt. Five tests passed with 195 assertions. No live retry, promotion, image write, or heavy build was performed.
