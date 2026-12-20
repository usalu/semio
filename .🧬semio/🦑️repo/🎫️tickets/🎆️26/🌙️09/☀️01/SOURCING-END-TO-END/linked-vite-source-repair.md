# Linked Vite Source Repair

The Sourcing Vite entry delegates to the shared framework OS builder. The managed launcher sets the explicit external-hub mode and URL, but the shared builder did not mount the existing linked-source helper. The builder now conditionally loads and installs the guard before the descriptor and static mounts, using the selected declared plugin directory and the declared extension `extends` relationship. Both possible local module roots are denied for the three Sourcing extensions. Other routes, including vendor, shard and unrelated extensions, pass the guard.

The host creates the Hub plugin source for the linked shell. Its admission first uses a complete verified local store; otherwise it compares local staged files against the Hub manifest and falls back to Hub download on a missing or mismatched file. The guard forces that missing-file path for the selected local module; it does not erase a verified store.

Repo-managed Bun tests passed: 2 suites, 56 assertions. The new test invokes the real shared configuration with the Sourcing inventory and a minimal activation receipt, runs its installed middleware through an HTTP server, checks all extension routes and unrelated paths, checks unselected behavior and rejects selected build mode. The existing policy fixture is independently checked with Ajv. No full build or managed browser was run.

Builder SHA-256 after testing: `3326a77f9f795f3fbf43281f794829cf440f252f34ea1ed27409c888f7d37c0d` (26409 bytes).
