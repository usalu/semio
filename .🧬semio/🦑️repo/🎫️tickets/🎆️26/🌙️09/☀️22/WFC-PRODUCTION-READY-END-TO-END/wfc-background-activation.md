# WFC background activation regression

PluginRuntime production command, opening, timer and document paths pass their captured actor activation to spawned-job routing and reserved-job execution. The ticket harness had not followed that contract after the authority change. It now mints a real actor-bound captured activation, passes it through each simulated route, and checks that a foreign actor activation is refused before work begins.

Focused Bun run `20261226T224039561Z-97454-s29ciw` passed 5 tests and 43 assertions, including the existing independent SQLite routing oracle. The harness uses a simulated shard and active lease callback; it does not exercise a live worker or change production authority.
