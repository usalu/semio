# Dirty Propagation Audit

`compute_dirty_set` in the neural engine scans all current edges for every reached vertex, scans previous edges for each removed vertex, and computes incoming signatures by scanning each full edge list per current vertex. For a chain of N nodes, a changed root causes roughly N(N−1) edge examinations for propagation alone. Existing tests cover unchanged, changed descendant, removal, and seed behavior but do not constrain edge visits or independently validate large graphs.

An indexed implementation is a plausible scaling improvement, but no current browser trace attributes the six-second evaluation deadline to this function. The historical trace attributes long gaps to reactor crossings. Avoid claiming browser improvement without a current profile. A safe implementation requires a language-neutral chain/diamond/removal corpus, independent reachability oracle, and an edge-visit bound; retain exact behavior for duplicate identifiers, dangling edges, and cycles.

## Implementation

The model now indexes incoming and outgoing edges and previous/current node ids. The retained-graph walk processes each edge at most once per index or reachable source. The JSON chain law counts index and traversal edge visits and bounds them by five times the edge count. SQLite recursive reachability independently verified the fixture’s 128-node expected set. The initial Rust run was interrupted before a result while waiting for snapshot infrastructure; the snapshot-off run is waiting for capacity. No browser timing claim follows from this change.

Traversal now stores borrowed identifiers and marks them when queued, avoiding duplicate queue entries and allocating final result strings once. The direct `repo cargo` test route was started after `repo test-rust` remained blocked by the memory warden for over three minutes.

A parallel Generation 2D compile found E0106 in `incoming_signatures`: its output lifetime was ambiguous between the tree and visit counter. The signature now explicitly borrows from the tree. The focused Cargo test remains queued under the memory warden; no complete Rust verdict yet.

The Generation 2D locked mutation check subsequently passed and compiled the neural production dependency with the lifetime fix. The separate chain-law test remains queued; its test-only code has not been verified.
