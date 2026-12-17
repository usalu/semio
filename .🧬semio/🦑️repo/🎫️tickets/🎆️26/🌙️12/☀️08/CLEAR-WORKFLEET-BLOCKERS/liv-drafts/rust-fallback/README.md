# Rust text fallback draft (liv-texts, Rust twin)

What: an unknown text key never panics or renders empty in Rust; it renders the neutral line `key {name=value, ...}` and reports a finding, exactly like the TypeScript `fallbackTextV1` and `renderMessageV1`.

Pieces (all in `pairs.json`, exact old to new replacements):
- `semio-framework-runtime-language`: new `fallback`, `report`, `findings`, `render` and the test `fallback_and_render_follow_shared_vectors` (reads the shared vector `runtime/language/tests/vectors` sections `fallback` and `render`, which stay in the tree; the TypeScript catalog test already checks them).
- 10 crates gain the dependency `semio-framework-runtime-language`: replica-journal, replica-engine, replica-undo, replica-delete-breaker, replica-converge, replica-daemon, replica-apply (module-hold, durable), repo-rust-change-command, repo-library-build-unit-exec, repo-cargo-lanes, plus repo-run-record (11 manifests).
- Renderers moved onto `render`: journal and engine faults, undo, delete-breaker, converge, daemon (notice, git-glue, supervise), module-hold, run-record (failure kind, abandoned reason), warden-note trigger words, rust-change phrase, test-rust message (crate repo-cli), units engine message, lanes bilingual.

Use: `python3 apply.py apply` re-applies (each pair must match exactly once, else SKIP is printed and nothing is forced); `python3 apply.py revert` takes it out. `make_pairs.py` rebuilt the pairs from HEAD and the working tree.

After LANDED: apply, then `repo cargo --store=shared --configuration=prototype -- check --lib -p <the 12 crates>` (the 11 plus repo-cli) so Cargo.lock refreshes, then the vector tests (`repo test-rust semio_framework_runtime_language::tests::fallback_and_render_follow_shared_vectors`) in flight 89. Not compiled yet: the installed repo binary was outdated when it was first tried.
