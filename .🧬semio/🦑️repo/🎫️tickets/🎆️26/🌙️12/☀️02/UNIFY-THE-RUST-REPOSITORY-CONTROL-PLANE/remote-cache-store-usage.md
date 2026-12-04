# Local store usage for remote-cache status

The Rust scanner traverses the namespace, object kind, shard and entries lazily. It reports total entries and logical bytes and retains at most four directory iterators. Hidden top-level namespaces, descendant directories beyond the shard, and directory-entry symlinks are skipped. Missing or non-directory roots return an absent store. The cancellation callback runs at entry, after every 64 visited directory entries and at completion.

The retained TypeScript status path now consumes the existing walker's entry and byte totals directly. The former status implementation built an index of all paths and modification times and iterated it a second time for the same two totals. Full index construction remains available for operations which inspect individual entries.

The fixture first failed to compile against the absent Rust implementation. The implemented Rust driver agreed with the independent TypeScript collector on empty, mixed and 132-entry stores. Cases include hidden entries at two levels, wrong-depth files and directories, file and directory symlinks, Unicode names, zero-byte files, absent roots and cancellation during traversal. The 132-entry store totaled 8,152 bytes. The local HTTP and JSON Schema status integration passed five tests and 80 assertions, including a maintained fixture at the status entry point. The localized Python text oracle and remote verification suites passed ten tests and 131 assertions. Public Rust route integration remains in progress.

[Runnable comparison](verify-local-cache-usage.mjs)
