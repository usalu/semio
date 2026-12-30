# Spatial pending-source publication fence

The 3D job writer may already carry the incoming revision while a target rebind or session base is still queued. Publishing a cached old nester view under that revision would make stale rows appear current.

The job now detects both queued target rebinds and session pending bases. While either exists it produces an empty preparing view at the writer revision, reports stage zero with unknown total, retracts provisional operations, clears queued operations, and requires restatement. It does not adopt an old layout or consume the restate requirement; normal publication resumes after the pending source is installed. The restating predicate includes pending sources.

A language-neutral fixture and standalone driver compile the actual pending-source, preview and publication-fence code against lightweight job stubs. SQLite independently supplies the full queued-target / queued-base / previous-restate truth table; all eight combinations passed. A native job regression checks the real writer revision, empty view, stage, retraction, and retained restate for both kinds of pending input. The native workspace test has not run. The host source reader reports the 3D run at 156222 bytes / 3114 active lines, with zero refused source closures.

The active 3D replacement remains synchronous; this fence is a publication prerequisite, not incremental model, lane, snapshot custody or retirement integration.
