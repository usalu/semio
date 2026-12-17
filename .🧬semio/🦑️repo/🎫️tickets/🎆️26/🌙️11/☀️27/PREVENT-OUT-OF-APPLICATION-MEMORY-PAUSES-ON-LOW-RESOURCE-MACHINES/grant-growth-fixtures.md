# Growth grant fixtures

Five test-only files now return the exact `extraMegabytes` requested for successful managed grants: compiler admission waits, deadlines, watchdog, and overhead-livelock, plus the component-pass parent fixture. Other granted booleans are independent admission decisions and were left alone. No production code was changed by this task.

The four admission suites passed with the registered cached Bun: 36 tests and 229 assertions. The component-pass parent integration was not run because it starts a nested native-build harness under current host pressure. The broker was being updated concurrently; this result applies to the source present during the run.
