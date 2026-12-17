# Scoped Cache Orphan Sweep

Scoped non-dry-run cache collection previously called global orphan-image and orphan-state-root sweeps while maintaining its selected containing image. The command now dispatches those two global sweeps only for unscoped real collections. Selected partition maintenance remains on its original route; unscoped and idle collection and dry-run behavior remain unchanged. The earlier remote-worker reclaim changes remain in the shared command.

Added a small callback-level scope test using language-neutral JSON cases and an independent SQLite oracle. Pinned Bun via `repo tools exec --light` passed run `20261211T010937146Z-96411-j3yfr6` (1 test, 9 assertions). No real cache GC or heavy build was run.

The new neutral tests now use `bun:sqlite` directly rather than invoking a platform-specific Python executable. Pinned Bun combined run `20261211T011052254Z-2553-qjk7yi` passed both files: 11 tests and 59 assertions. Source inspection confirms unscoped `gc --idle` sets `wholeGc` and invokes `reclaimImages` with its idle dry-run setting, so real idle collection still reaches both global sweeps. Existing unrelated Python oracle remains unchanged. No real GC was run.
