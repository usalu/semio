# GIS Test File Routing

The canonical artifact test adapter delegates to Vitest. The test-file runner policy now recognizes named test API imports from its exact path as Vitest imports, leaving Node-only unowned files on the existing plain Bun route and preserving config and DOM ownership rules.

The language-neutral file-shape vectors cover the adapter and a similarly named non-adapter path. The file-shape test compares import detection to the independent Python oracle and validates the expected declaration. Before the policy change, the adapter pattern did not match; the new policy matches the actual GIS demo import.

Validation: registered Bun ran file-shape-routes.test.ts: 4 passed, 0 failed, 53 assertions. The installed repo test-file --dry-run still refused all four GIS examples because its sealed snapshot f7af9a0fbd40 predates the policy edit. The live policy and vectors are validated, but the CLI needs a refreshed sealed implementation before its end-to-end route can be verified. A separate repo test-file run was cancelled after it remained pending under capacity pressure.

Files changed: test-file/🔣️.json, test-file/🧪️tests/file-shape-routes.json, test-file/🧪️tests/file-shape-routes.test.ts, and this report.

## Follow-up verification

After sealed promotion to 3b8505ac95a5, `repo test-file --dry-run` routed all four GIS examples to Vitest (exit 0). Actual `SEMIO_OFFLOAD=never repo test-file --json` still refused them because native execution selected the older door snapshot 92a295488358 while the source snapshot was 8d8d7c8f92a2. Launcher reinstall is in progress.

The registered Vitest 4.1.12 runner executed the exact four GIS example files with the retained `gis-vitest-routing.config.mjs`, one worker, and no whole-tree clone: 4 test files and 4 tests passed, exit 0. This verifies the actual Vitest adapter contract independently of the stale native execution snapshot.
