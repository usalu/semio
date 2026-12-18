# MCP Publisher Physical Read

The missing-component publisher previously checked a path's size and then used an unbounded `readFile`, allowing a concurrent change after the check to allocate beyond the 8 MiB limit. It now uses the repository physical file observer with a finite byte and work budget, verifies the single-link path identity across the observation, and decodes strict UTF-8. Cancellation retains the original signal reason.

The neutral fixture exercises an actual same-size atomic replacement and an in-place rewrite after the physical descriptor opens. Both cases were refused as changed by the publisher read with the real filesystem observer; SQLite independently supplies the expected result. The focused cases passed under `repo capacity run` (2 tests). The existing complete publisher suite could not load because the shared workspace's native-build backend contract did not export `withNativeStorageSelectionAtV1` at test time.

This bounds and checks individual reads. It does not retain one catalog generation across its separate files or prevent another catalog writer from publishing between reads; the publication and selection owner described in `mcp-catalog-retained-reader-boundary.md` remains open.
