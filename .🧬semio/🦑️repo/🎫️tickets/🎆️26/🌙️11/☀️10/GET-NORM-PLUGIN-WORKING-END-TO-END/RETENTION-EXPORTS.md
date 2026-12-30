# Closure content retention exports

The bounded age/count/byte planner now has the distinct name `planClosureContentBoundsV1`; the age-based planner retains the name used by cache GC. The bounded prune calls its own planner, and declarations cover all exports. Both operations preserve their existing semantics.

Node `--check` passed. The focused Bun test compared the existing language-neutral bounded cases with the independent Python oracle and passed; the existing age-based neutral vectors, Python oracle, and dry-run collection test also passed. Each ran through repo under a 192 MB grant.

`pruneClosureContentV1` calls the bounded planner, but a repository source search found no caller of that prune. The active cache-GC content phase calls the separate age-based collector, so this fix does not establish automatic count or byte enforcement.

## Concurrent collection audit

The active content collector lists every directory entry and deletes a planned pathname without a per-record ownership or live-reference filter, lock, or revalidation. The content writer uses a PID-named temporary file followed by rename, and the reader validates then touches the pathname; neither coordinates with GC. A reuse or replacement after listing can therefore be removed from under the user, and the existing bounded prune also lists arbitrary files and can select a live temporary file. The age grace reduces exposure but does not close this race. Missing content falls back to re-derivation, but age/count/byte limits cannot safely be broadened under the requested live-reference protection. Safe integration requires a shared cross-platform writer/reader/collector claim or equivalent identity-fenced delete protocol, candidate validation that excludes active temporary files, and concurrency tests. No destructive GC broadening was made.

## Streaming boundary

The active collector first obtains the directory name list, stats every listed item, and forms all candidates before any removal; it returns pre-removal counts and bytes, and on cancellation during deletion returns only `cancelled`. An `opendir` iterator can observe entries created after traversal begins and interleave deletes with enumeration, changing the candidate set and error/cancellation timing. More seriously, neither traversal has a shared writer/reader claim and a second stat cannot atomically fence rename or touch before unlink. Streaming alone therefore cannot meet both the requested existing behavior and protection against concurrently reused or replaced records. A safe bounded-memory design needs a cross-platform snapshot or generation/claim protocol shared with the writer and reader, and bounded candidate storage under that protocol; no collector change was made.
