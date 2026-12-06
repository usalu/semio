# Managed Streaming Run 0848

The run captured snapshot `3c6f79a16c5c` and obtained a retained 768 MB `test-file` grant. The test runner was PID 66250 under test-file PID 64271, with separate reapers. Its exact invocation was Bun test with a 300000 ms timeout; there was no Cargo or stub-Cargo child when sampled. The runner was still alive and emitted outer Script heartbeats, but no test-case result.

The fixture calls actual `withCompilerCapacityConsumptionV1` under its issued control. Capacity status attributed a `cargo-growth` waiter to runner PID 66250, labelled with this test-file grant ID; this is real nested host admission despite the fixture's simulated physical-memory input. The fixture establishes its compiler control with a nominal 120000 ms bound. Its exact deadline start and any inherited or stretched bound depend on issued control; a heartbeat is not evidence that the callback or compiler has advanced.

The actionable evidence is the first source-admission activity, Bun `(pass)` or `(fail)` with the earliest substantive cause, followed by the structured test-file result and snapshot-currentness report. No process was modified and no duplicate test was started.
