# Capture capacity with an in-flight writer

The neutral capacity fixture now covers a blocked submitted PUT held across 64 retired admissions. A SQLite oracle retains the older active row and evicts the oldest retired row. The real worker admits each new route, reports the oldest retired route unavailable and the newest cancelled, emits no premature writer terminal, then returns exactly one correlated released terminal and retains the archive after the PUT completes.

The focused worker-wire suite passed: 6 tests, 225 assertions. No production files were changed.
