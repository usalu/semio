# Puzzle TS test failures (5), 2026-12-06
Causes and fixes (all on the test side; no Rust or product edits):
1. 5d rust-package-commands test: the target in 5d-react project.json (mtime Dec 02) gained `--activated`; test (Nov 11) was stale. Added the flag to the expected command (line 56).
2. 2d text inverse test: Rust cursors moved from `close_step(grant)` to effect-based retirement. Markers now `cursor_retire(&mut self.identifier,effect)` and `self.preparation.close_step(effect)`.
3. 2d text prepare test: `PagedUtf8BoundedOrdCursor` no longer exists; the source uses `Puzzle2dLookupCursor`. Marker replaced.
4. 2d text candidate test: markers now `cursor_retire(&mut self.snapshot_clone,effect)` and `self.preparation.close_step(effect)`.
5. third-party-puzzle-2d-1 case: test-file runs cases at level quick, and all four scenarios were @level-long, so nothing ran (not-exercised = failure). The first scenario (graphology topology oracle) is now @level-quick; it runs in ~9 s and passes. Siblings (mutate-puzzle-2d-1, third-party python, 3d/5d mutate) have the same all-long shape and will fail the same way under test-file.
Note: markers 2-4 remain source-text greps (kept; they are the tests' only check of the Rust close path, behavior parts are untouched).
Result: `repo test-file` on the 5 files: 5 passed, 0 failed.
