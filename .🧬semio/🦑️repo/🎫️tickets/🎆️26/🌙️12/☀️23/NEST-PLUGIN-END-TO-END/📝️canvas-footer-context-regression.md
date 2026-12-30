# Canvas footer context regression

The focused test executes the actual `useCanvasAndFooter` and `useBuildShellContext` function bodies with deterministic React and UI ports. It checks context-menu listener registration and cleanup, the selected window action's owner and source, and the shell dispatch sequence against a schema-validated language-neutral fixture. SQLite independently counts the expected dispatches.

The test also reconstructs the former call with missing `scope`, `dispatch` and `windowMenu` in memory and verifies that the hook throws. The current call passes. The pinned Bun native fallback completed one test with seven assertions. The stock `repo test-file` invocation was canceled while queued behind a large graph plan. This is a focused function-level test; it does not claim a browser or full Vite run.
