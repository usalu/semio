# Cargo unit-cache loss producer

The active preview run failed before test execution after the unit-cache entry pruner imported a missing `💾️store/🕳️loss/🟦️.ts`. The restored implementation follows the existing Rust pruner's shared nine-case `prune.json` vectors, including prevalidating all digest references before checking existence and checking output, stdout, then stderr. It appends bounded `LossPass` records to the authored loss history, including a best-effort free-space and latest CAS collection cap/reserve observation.

The new neutral-vector test failed first on the missing module, then passed all nine cases and a schema-validated telemetry check with SQLite and Ajv (20261227T040901100Z-21477-qfr4n2, 21 assertions). The exact six preview tests were rerun as 20261227T040939630Z-33054-660373, but an independent missing fleet refusal store-reader caused actor-typegen to stop before the test binary. No preview acceptance is claimed.
