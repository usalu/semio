# Disabled original refresh owner key binding

The unselected manifest overlay `🗑️generated/bim-refresh-owner-key-stage/review.json` has SHA-256 `13a303340541c0dae9f99874ca7dc448a1cde2aabac87b5afc93c8f9a03a52af`. It is based on the pinned original manifest source, independently of the surface overlays.

The original command receiving owner can read an acknowledged NativeCloseKey from PluginRuntime. Behind a hard-false flag, it funds and records that key before driving the refresh, checks that the current key matches it and the exact cell allocation inside the instance-registry borrow, and rechecks the live key before and after each refresh advance. A mismatch refuses while retaining the original key; the existing command cleanup remains responsible for retiring the refresh and its parent. The unmodified ordinary path never enters the key branch.

This is partial owner binding, not completed custody or a witness issuer. The surface completion method is private and does not expose a typed, non-forgeable handoff to the manifest owner; empty or partial refresh therefore cannot yield a completion here. Native scheduler cancellation, cleanup after stale-owner refusal, cross-turn lifetime races and funded retirement need execution tests before composition or enabling. A raw copied key is not an owned lifecycle lease.

Tree-sitter source checks and SQLite vectors exercise the candidate's guard shape, not the native scheduler. Native compilation remains blocked by insufficient machine capacity.
