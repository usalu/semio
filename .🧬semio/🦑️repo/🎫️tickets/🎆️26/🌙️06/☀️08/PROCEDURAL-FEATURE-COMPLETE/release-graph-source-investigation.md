# Release graph source investigation

The full build run `20261226T174031158Z-93929-t0bqzw` encountered an absent `playground-targets/🎯️release-source.mjs` imported by the graph inference module. The missing module, declaration, JSON corpus and dedicated test appeared in the shared worktree during this investigation. No graph source was modified here.

The new implementation keeps `viteBundleSources` in every case and only scopes freshness to Vite and browser entries when `browserSessionFactories` is explicitly an empty array. The existing cache inference suite expected a contribution without this property to use freshness and omit the broad group. These expectations need reconciliation by the concurrent owner; both targeted test files were submitted to repo test-file.

The combined test-file invocation remained pending for more than two minutes and was cancelled without a result.
