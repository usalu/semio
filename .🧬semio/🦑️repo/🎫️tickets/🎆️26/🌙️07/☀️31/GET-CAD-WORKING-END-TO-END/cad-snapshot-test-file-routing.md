# CAD Snapshot Test-File Routing

Two earlier durable nested-Python invocations at source snapshot `sha256:100f5eb89e26` printed native `unknown flag` errors for `--lang=en` and then `--remote-only`. Their exact native dispatch cause remains unverified; the prior snapshot cannot be equated to a later result.

A current nested-Python invocation of the same flags against an existing small test captured snapshot `sha256:ab0a72415a38`, resolved the real test file, and reached the test-file remote admission path. It returned the structured refusal `infrastructure: cache endpoint unreachable`; it neither executed locally nor emitted an unknown-flag error. A negative-selector snapshot probe likewise reached the test-file resolver. No CAD compiler was launched by these probes.

A language-neutral launcher vector and a focused regression now exercise the real repo launcher, its script entry, `test-file`, `--lang=en`, `--remote-only`, `--dry-run`, JSON, and a valid test path. The Bun launch suite passed 2 tests and 29 expectations, including the independent SQLite argument oracle. This guards the launch boundary but the dry-run test alone does not prove remote execution.

The offload owner reports `cache endpoint unreachable` whenever its `/healthz` fetch fails, times out, or returns a non-200 status; the refusal does not distinguish those causes. A later repo-owned `remote-cache status` reports the generation 13 g1-server cache on port 6094 reachable and authorised. That later observation does not identify the earlier failure. No remote service was restarted or configuration changed.
