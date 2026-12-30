# Release source scope

An omitted optional renderer root produced a literal `{workspaceRoot}/undefined/🖥️renderer/⚛️react.ts`. The release source scope now omits that entry when no renderer root is supplied; when supplied, the authored renderer remains included. Factory-bearing and undeclared contributions retain the orchestrator scope.

The ticket Flow witness had expected an orchestrator, but the current authored Flow contribution explicitly declares an empty `browserSessionFactories` array and a release Vite config. Existing product tests require factory-free Flow to use explicit freshness entries. The ticket witness now reflects that current contract and, without an optional renderer root, asserts the release config and browser entry.

The schema-backed neutral fixture added an absent-renderer case, independently checked with AJV and SQLite; it failed before the fix and passed afterward. Focused fixture, existing Flow/BIM release suite, and ticket suite passed 10 tests and 59 assertions (runs `20261228T024304478Z-4471-c4r9cf`, `20261228T024304121Z-4472-lqtg0a`, and `20261228T024303423Z-4470-bb705g`). No native build or manifest publication was performed.
