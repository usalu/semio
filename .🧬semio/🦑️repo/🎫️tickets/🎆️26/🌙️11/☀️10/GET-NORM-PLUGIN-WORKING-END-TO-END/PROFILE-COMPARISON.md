# Profile Comparison Authorization

The comparison had called the public model reader for both modes with one invocation, although that reader requires the intent mode to equal the Original build mode. One of the two calls therefore always failed.

The comparison now uses the real invocation and retained artifact reader directly for both exact resolved model generations. It verifies each retained model, keeps both readers alive through comparison and rechecks, and exposes no cross-profile model reader. The ordinary reader and its mode guard remain unchanged.

The lightweight Bun regression passes both release and prototype Original cases and checks nested retention, rechecks, and cleanup on a descriptor mismatch. It mocks the artifact custody boundary; a real retained-pair command remains necessary for integration verification.

The mock-based cases run in separate Bun child processes launched through the repo tool registry, preventing module replacement from affecting other suites. Both cases passed after isolation.
