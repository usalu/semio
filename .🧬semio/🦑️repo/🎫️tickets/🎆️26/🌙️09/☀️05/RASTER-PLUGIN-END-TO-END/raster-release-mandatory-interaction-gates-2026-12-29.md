# Required Raster browser checks for Pages staging

The full publication path now schedules blend-mode live preview and history, scaled PNG and JPEG exports, retained-follower handoff, and original-writer archive proof without relying on process environment flags. The scenario runner and its schedule proof use the same scene rosters. The diagnostic runner still supports opt-in flags, scenario filtering, and the sparse-layer-thumbnail witness. Staging continues to reject filtered publication runs.

The neutral release roster fixture gained four required scenario names. SQLite independently counted each name in the schedule. The regression test failed with four zero counts before the fix (run 20261229T155546883Z-603-wjse1e), then passed with the default roster, Sharp blend oracle, diagnostic selection, and stage ordering tests (19 passes and 30 assertions, run 20261229T155626780Z-1323-e0jisj).

This validates gate selection and staging order. The exact successor has not yet run the packed Chromium checks.
