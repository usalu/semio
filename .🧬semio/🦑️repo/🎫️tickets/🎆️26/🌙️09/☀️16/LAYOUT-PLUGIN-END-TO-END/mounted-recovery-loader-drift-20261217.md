# Mounted recovery loader drift — 2026-12-17

The stored-generation preview reported that the live build tool could not load withRepositoryCachePartitionRecoveredMountedChildV1; its printed module path is truncated. A subsequent bounded recursive scan of current TypeScript source in the complete framework products tree and process module found no occurrences of that symbol, including no active consumer or owner export. This does not prove that the earlier diagnostic was mistaken: source may have changed between loader resolution and inspection. It does mean that a live edit to that named edge cannot be grounded in the present source.

The preview itself proceeded under stored generation 95b3b36bd5e2; this is not a successful live-loader test. A fresh governed live-loader diagnostic is needed to identify any remaining eager import. No compatibility export, fallback authority, source mutation, compiler, mount or daemon operation was introduced by this audit.
