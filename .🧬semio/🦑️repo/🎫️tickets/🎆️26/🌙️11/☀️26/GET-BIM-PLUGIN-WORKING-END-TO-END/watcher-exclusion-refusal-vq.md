# Watcher Exclusion Refusal VQ

VQ layers the macOS exclusion-registration guard on VI. A refused exclusion releases the unscheduled stream and returns failure before queue scheduling or readiness; the existing initial tagged backend failure and restart owner cleanup remain responsible for termination. A deterministic macOS unit test exercises rejection and acceptance without a global injection flag. The source pin is SHA-256 `de1902c786f7a0f0bce7acf9cd8922207d6b276d641399ff8949207726606d3f`, 72,719 bytes.

A managed Bun check verified the guard precedes scheduling and the pin was regenerated. Rustfmt was unavailable on PATH; no Rust compilation, native watcher launch, or runtime test was performed. The staged test exercises the shared decision helper, not the actual FSEvents API.
