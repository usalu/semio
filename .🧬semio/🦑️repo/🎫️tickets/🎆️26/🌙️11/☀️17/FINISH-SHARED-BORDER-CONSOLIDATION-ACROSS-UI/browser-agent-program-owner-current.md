# Browser agent program ownership

The browser route previously chose the primary session as soon as its plugin-local numeric instance ID matched. A hosted plugin with the same number could therefore lose a valid owner-bound read, and an instance-only mode request reached one of the colliding programs.

The renderer now checks the full mounted plugin, artifact and window tuple for owner-bound calls. Instance-only requests require a unique live match, in line with native AgentBridge. Mode and view callbacks receive the resolved program, including the hosted workspace ID. A mode request must name one of that program’s declared modes. The external bridge wire remains unchanged, so an instance-only request cannot distinguish two colliding programs.

The new Bun regression checks the real artifact route against a neutral fixture and a SQLite owner query. It reproduced the collision on the old route. The route and replacement suites passed 50 tests with 519 assertions, and the bridge transaction suite passed 12 tests with 73 assertions. The shared renderer mode corpus now drives the actual browser route. Three targeted production and test TypeScript files reported zero diagnostics. The canonical browser AgentBridge suite subsequently passed all 26 tests, including the mounted hooks.
