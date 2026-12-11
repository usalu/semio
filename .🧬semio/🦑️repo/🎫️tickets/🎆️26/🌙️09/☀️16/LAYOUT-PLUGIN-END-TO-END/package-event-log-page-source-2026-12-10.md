# Package Event Log Page Source — 2026-12-10

The Event Log now admits a RecordSource bound to its LogStore, table and key, capturing the current generation, mutation frame offset and entry. Each read is limited to 64 KiB, holds the same cross-process exclusive lock as writers and compaction, refreshes the index, and rejects deletion, mutation or compaction with Stale before reading. An unrelated record write preserves the source. Same-byte replacement and delete/recreate still invalidate it. A caller must abort its operation and re-admit after Stale; this is a bounded fail-closed source, not a retained source surviving compaction. The handle lifetime ties it to the store and does not establish Layout publication/link authority. Direct unmanaged filesystem replacement is outside the log protocol.

The neutral page fixture and Rust regression cover page bytes against an independent SQLite query, limits, unrelated writes, same-byte replacement, deletion, recreation, compaction across two handles and cancellation. The regression was written before implementation. The independent Node SQLite oracle passed all three fixture pages. Remote-only Rust test execution did not start because fleet observation timed out; no Rust pass is claimed. No local build was started under host pressure. The DB executor and Layout actor have not been connected; their retained ownership and authority contracts remain separate work.

Files: Event Log root Rust module, index Rust module, tests Rust module and tests/🔣️pages.json.

The shared_source method retains Arc<LogStore> for cross-call owners; a regression checks reading after the caller releases its Arc. The borrowed source remains available.
