# Archive custody boundary

Implemented the missing uncertain-custody error and settlement of guest-admitted archive operations, preserving exact bigint operation IDs and requiring acknowledgement before clearing the document cache. Updated archive wire types and host admission to use exact u64 identities and validate operation and sequence ranges. Cancellation wakes a pending poll and observed cancellation remains paced.

The requested World3d gumball test passed (10 cases); six archive-focused test files passed (10 cases). A targeted typecheck was cancelled after its snapshot became stale while waiting for capacity; no typecheck result is available.
