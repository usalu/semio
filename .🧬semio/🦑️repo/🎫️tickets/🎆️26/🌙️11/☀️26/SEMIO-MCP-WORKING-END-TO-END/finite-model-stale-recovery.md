# Finite Model Stale Catalog Recovery

After model publication, a concurrent change to unrelated catalog inputs made the final publisher inspection raise `McpCatalogStaleV1`. The finite model owner now handles that typed condition once: it invokes the same configured catalog stage, re-observes the publisher, requires the original plugin ID, crate path, package ID, package name and role, and reruns the existing publisher/model/publisher receipt verification against the new observation. It never repeats the build. Cancellation, changed identity, refresh failure, other errors and a second stale result remain failures.

The neutral JSON fixture covers the typed recovery, all five changed identity fields, an unrelated error and a repeated stale result. Ajv validates the fixture schema and SQLite independently evaluates the recovery outcome. Cancellation during refresh has a separate test. The focused light Bun suite passed six tests and 85 assertions after demonstrating the stale case failed before the change. No model build or SDK session was started.

Touched: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-finite-model.ts`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests/mcp-finite-model.test.ts`, and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests/mcp-finite-model.json`.
