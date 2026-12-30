# Host reload drain custody

The failures in 20261227T082957919Z-73999-lcizv9 were stale test expectations. The retained pre-fingerprint checkout and live host service had identical SHA-256 52386cfc8cdaf8e4b2835a8ad18314ccdfe11e18f79c340ba1cfcb51940e8878 before this task (20261227T083756886Z-27905-4vb5j3). Its drain decision never cuts a reload or superseded service while consumers await a result; the authored drain-consumer neutral vectors and independent formulation explicitly require that contract.

The older reload tests and Python oracle still expected a stall to cut a live consumer. The tests now verify silent, replay-only and advancing work all complete past the configured stall threshold while awaited, and the oracle reflects the consumer-custody contract. A misleading service docstring was corrected; the production drain behavior did not change. The earlier fixture fix binds each test service and client to the same temporary workspace.

Verification: 20261227T083855423Z-31444-83000p ran the complete reload and drain-consumer suites: 16 pass, 142 assertions. All services were test-owned; no shared host or active immutable release was stopped or modified.
