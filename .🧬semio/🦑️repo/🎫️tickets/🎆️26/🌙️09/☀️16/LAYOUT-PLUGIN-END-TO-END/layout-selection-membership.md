# Layout selection after publication

Layout registered its frame domain as `Flat`. The plugin host intentionally omits that domain from its post-commit membership check, which allowed a selected frame ID to outlive its deletion. Selection drives Blueprint outlines, Inspection and the next invocation of selection-dependent commands.

The Editor now projects frame IDs into the existing framework interaction topology as parentless elements. The host can validate selection against the new document generation after typed commits, page deletion or history publication. The existing interaction topology cache keys its full answer to the document and configuration generation. The projection walks the frame list and allocates an entry per frame on a cache miss. Large-document latency has yet to be measured.

The existing registered action fixture now asserts that Delete Selection removes the frame from both the artifact and the live interaction selection. The new neutral fixture passed the independent SQLite membership check. Native execution and the associated browser journey remain pending. The running browser publication captured its source cut before this change.

## Browser acceptance

The `editor-selection` driver opens the Demo, adds and selects a rectangle, and runs Delete Selection through the Blueprint context menu. It checks that only the added frame disappears, both Blueprint and Preview repaint to their prior pixels within the existing tolerance, and the next Blueprint context menu has no Delete Selection item. It requires the two selection-owning Editor files in the exact served publication to match the live worktree, so the existing pre-fix cut remains usable for its six other journeys.

Node syntax, the driver plan, four normal publication-proof cases and the stale-selection source refusal passed. This journey still needs Chromium on a post-fix artifact.
