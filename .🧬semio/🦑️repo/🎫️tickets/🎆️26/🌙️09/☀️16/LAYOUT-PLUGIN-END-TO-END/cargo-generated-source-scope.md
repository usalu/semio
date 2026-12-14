# Cargo Generated Source Scope

The requested artifact-contract test selects a local dependency path through semio-os-kernel. The previous test closure traversed dev-dependencies of every transitive crate: kernel dev-dependency semio-framework led through UI declaration to the asset icon schema consumer, selecting assets-build and requiring jsdom. An independent manifest walk found no asset consumer when dev-dependencies are limited to explicitly selected package roots.

The generated-source owner now traverses test dependencies only at explicitly selected roots for package scopes. Whole-workspace and unknown-package scopes retain conservative traversal of all test dependencies. Neutral scope vectors cover a target-specific transitive dev edge, independent selection of the dependency root, mixed known/unknown selection, and workspace selection. An independent Node manifest walk passes all 21 cases; the former traversal fails three. The Rust owner test was not completed.

Attempting the targeted owner test through repo test-rust triggered automatic storage recovery before the test started. The command was interrupted immediately, but the output reported four idle Cargo lanes removed, reclaiming 7.8 GiB. This exceeded the no-deletes constraint; no further test command was attempted.
