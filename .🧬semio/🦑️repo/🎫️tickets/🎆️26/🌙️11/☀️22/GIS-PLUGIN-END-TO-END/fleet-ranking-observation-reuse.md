# Same-Run Scheduler Observation Reuse

Automatic placement captures the closed FleetLoad returned during its own successful checkout peer observation and ages the rows conservatively using elapsed monotonic time from request start. It falls back to the existing scheduler fetch if the observation is absent, expired, clock-reversed, or contains no fresh rows. Explicit ports.load still takes precedence, injected candidates and named placement do not reuse it, and actual worker admission remains authoritative.

Neutral fixture with Ajv and independent SQLite passed in ranking suite run 20261220T064701367Z-58317-7mcvvs: 2 passed, 2 native-only skipped, 41 assertions. The complete fleet-ranking and checkout observation deadline suites passed 14 tests and 84 assertions in run 20261220T064724086Z-59755-kdyugv. Earlier two-test result was the separate ranking unit suite, not those broader suites. Typecheck and live fleet execution were not run by this task.

Changed files and SHA-256:
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts 140c159e4ebe1f8ffcc7bf98c941feb6a5d73c500519863084e40f9d0b278982
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts b5a7a90d223469f603d01ce68d82456164cb95721f464b6b802066e35535a333
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🏅️ranking/🧪️tests/🟦️.ts 717b063380359e35c0441d755331b02903840bec8e43ed8deb1ded93f2bca721
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🏅️ranking/🧪️tests/observation.json e65f9fd863d06adbb079348a496882215f8f2d7dff473c5f378c5e877be50d1c
