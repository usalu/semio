# Compiler rebirth empty-directory import

The compiler rebirth ports imported a missing 🧹️empty.ts. Added the module to remove unknown, immediately empty top-level directories only. Known entries, files, symlinks, and nested or nonempty directories stay in place; the safety callback runs before each removal and any error stops cleanup. Cleanup is nonrecursive.

Added the language-independent empty.json fixture and empty.test.ts; AJV validates its shape and SQLite independently selects the expected surviving entries. The test exercises a rejected safety callback in a ticket scratch directory.

Validation: repo tools exec --light bun -- test ./…/🔄️rebirth/🧪️tests/empty.test.ts passed (1 test, 7 assertions); a light Bun import of ./…/🔄️rebirth/⚙️ports.ts passed. No actual storage rebirth was run. Standard test-file and typecheck attempts waited for saturated machine capacity and were cancelled.
