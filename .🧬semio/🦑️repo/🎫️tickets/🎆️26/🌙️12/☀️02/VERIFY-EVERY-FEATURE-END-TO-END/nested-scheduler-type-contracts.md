# Scheduler invocation type contracts

The strict no-emit check reproduced TS2345 for the nested work context and TS2339 for the dependency readmission discriminator. Nested invocations are already inside the caller job. Their work callback receives its identity, signal and progress function. The callback type now requires only those fields. The scheduler ticket runner keeps its full context for callers that enforce the issued memory reservation.

The stale-implementation declaration now describes the optional runtime dependency readmission marker and environment parameter. The dependency exit case is authored in the existing admission schema and is still forwarded to its owner.

The same strict TypeScript command reports zero diagnostics in the scheduler file after the change. It exits 2 on 21 other imported diagnostics in the live checkout and does not establish a clean repository-wide baseline. The before run reported 25 total diagnostics. Only the two local diagnostics are attributed to this repair.

The JSON cases and independent SQLite queries exercised nested job and signal reuse with and without cancellation and forwarding of a dependency readmission versus retry of an ordinary failure. Together with the existing stale-code suite, three tests passed with 13 assertions.
