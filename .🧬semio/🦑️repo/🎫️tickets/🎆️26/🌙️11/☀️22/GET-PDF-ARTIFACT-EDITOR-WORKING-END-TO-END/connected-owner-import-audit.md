# Connected Owner Import Audit

The connected owner eagerly reached graph loading through storage and build helper barrels. The shared graph-storage module now imports its existing graph validator directly from the contract that the graph entry re-exports. Connected bootstrap paths also use existing concrete owners for stable-file reads and custody operations; their checks and original implementations are unchanged. Alias-aware static traversal no longer finds the owner-halves path.

A bare owner import advances past owner-halves and currently stops at the independent missing `nativeImageGrowCeilingBytesV1` export. Bare execution cannot prove parent authority, and no managed provider execution was attempted. The retained completion group test passed with 21 assertions.

The remaining rotation import came through the graph/storage headroom planner, which eagerly imported image maintenance before knowing whether growth was required. Headroom now loads the same `growElasticImageToV1` only after a grow verdict; the original maintenance checks remain mandatory on that path. The bare connected owner now imports through to its expected missing issued-parent refusal. The headroom admit/reclaim/refusal suite passed (3 tests, 8 assertions). The actual grow path remains blocked by the separately incomplete rotation APIs and fails closed.
