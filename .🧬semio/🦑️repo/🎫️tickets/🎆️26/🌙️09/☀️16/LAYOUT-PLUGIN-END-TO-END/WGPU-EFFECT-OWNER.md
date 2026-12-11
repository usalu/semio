# WGPU Program Effect Owner

Direct guest action and command results now carry the emitting plugin and instance to the active-tool register, including deferred batches and continuations. Existing controller-only callers and document-session cancellation rules are unchanged. The collision fixture mounts two sessions with the same controller and asserts that a deferred effect changes only the emitting instance.

The included Rust fixture is wired through `shell-tests-input-2`. `repo test-file --remote-only` recognized that suite but could not run it: the shared fleet store did not answer and no idle machine was available. No host compilation was attempted.

## Independent Lightweight Checks

A temporary harness extracted the actual `write_active_tool` method and `SetActiveTool` match arm and compiled them with pinned `rustc 1.99.0-nightly (9f36de775 2026-07-19)`. It passed matching plugin and instance against two same-controller sessions, stale plugin and instance owners, unchanged-tool refresh suppression, and controller fallback without an owner. The harness used simplified surrounding types; it does not compile or exercise the complete shell, asynchronous queue, or guest dispatch.

Pinned `rustfmt 1.9.0-nightly (9f36de775b 2026-07-19)` parsed all four modified implementation files and the Rust test file using `--emit stdout`. The full Rust suite remains unrun because remote execution had no available worker.
