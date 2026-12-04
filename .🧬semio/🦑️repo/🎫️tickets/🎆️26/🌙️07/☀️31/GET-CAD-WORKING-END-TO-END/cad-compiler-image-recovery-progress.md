# Compiler Image Recovery Progress

The compiler image collector counted consecutive rounds with no reported lane, incremental session, unit or temporary removal. Its state machine could report `stalled` in the same round that a fresh physical measurement showed reclaimed space. It also omitted successful stale-target and local stale-unit retirement counts.

The new watcher records progress when the volume gains space or the collector reports a removal, including stale targets and retired units. The existing no-progress round limit still applies. Physical measurement, cancellation and ownership decisions continue through the existing collector ports.

The schema and SQLite reference cases cover physical space gained during another collector's turn, stale target removal, local stale unit retirement and a genuine no-op sequence. The old implementation failed the measured gain case with a `stalled` result despite recording 64 MiB freed. The full collector suite passed 19 tests and 1,018 assertions after the fix, and the scoped diff check passed. The current native sewing request still runs under its older frozen code and awaits disk-image admission.

A new signed g1-m04 dry run `e3dc4a33dfc9` was refused as busy while that worker's owned recovery was restarting. It freed no files and yielded no independent reclaim estimate. Existing Linux inode recovery remains with that owner.
