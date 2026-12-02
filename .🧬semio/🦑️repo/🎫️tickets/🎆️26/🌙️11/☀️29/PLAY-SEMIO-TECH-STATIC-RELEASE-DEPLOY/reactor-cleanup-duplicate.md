# Reactor Cleanup Duplicate

The frozen cleanup-turns source has two plugin_deferred_live_cleanup_runnable definitions at lines 482 and 507. The shared source has one merged implementation: it retains live guest filtering and starvation/ingress checks while tracking the deferred-retirement state and preserving lock-contention fallback. The reactor poll caller passes whether ingress exists. The exact source diff only merges these functions and removes the duplicate. The deferred-retirement owner and cleanup-pump supporting sources are byte-identical across the two roots.

Shared SHA-256: 7bc94127828e0695b691f054879a3593be3519dc2b662a503f71a32b234cf3cf. Frozen SHA-256: fbbfc7f9ca73f96618fb4e97bb534977e987f54f4142b0f05e4c7fe544e9ea79. These are source comparisons, not a compilation. No source or running process was modified.
