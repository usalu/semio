# Retained Compiler Store Mode

The signed Hub retry reached the scheduler and failed because the retained compiler store's environment lacked `SEMIO_BUILD_MODE`. The nested artifact caller already supplied its validated mode, but retained reuse returns the outer store and its original environment rather than the nested environment. The compiler-store owner now places its explicitly validated `mode` in the store environment when the store is created. This applies to every caller and ensures the store's environment agrees with its own mode, including across retained reuse; existing control and storage checks are unchanged.

The neutral fixture covers both valid modes and a missing or conflicting incoming environment. Before the fix, the test of the actual compiler store environment expression failed with expected `release`, received undefined. Afterward it and the existing actual scheduler/consumption tests passed 8 tests and 183 assertions via registered light Bun. These tests do not establish full signed Hub startup. No compiler build was started.

Changed files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts`, and its `🧪️tests/store-mode.json` and `store-mode.test.ts`.
