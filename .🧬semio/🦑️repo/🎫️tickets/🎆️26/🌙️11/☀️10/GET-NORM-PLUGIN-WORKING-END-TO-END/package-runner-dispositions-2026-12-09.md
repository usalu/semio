# Package Runner Dispositions (2026-12-09)

The package-runner test looked for all retained routes in each editor's actions. The deployed descriptors and the source constants `NORM_EDITOR_ACTION_IDS` and `NORM_EDITOR_COMMAND_IDS` agree: `setSelectedCheckId` is an action, while `setField`, `insertItem`, `removeItem`, and `applyRemedy` are commands. All 15 editors declare the expected migrated disposition in the appropriate collection. This was a stale test, not a missing runtime declaration.

The test now looks up each route in its correct collection and requires exactly one match before checking admission. `repo tools exec --light bun -- test './✏️s/🔌️plugins/📕️norm/🧪️tests/🔬️package-runner/🟦️.ts'` passed: 1 test, 155 expectations.

The normal `runTestScript` entry point had the same stale lookup. It now shares `retainedRouteDeclarations` with the focused test and rejects missing or duplicate declarations. The focused test covers action versus command selection and duplicate/missing results: 2 tests, 158 expectations passed. The full package script was not run.
