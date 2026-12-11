# Serve Existing Activation Refusal

The React `--serve-existing` path called the same activation entry point as managed compilation. A stale or incompatible host became a `ConcurrentEditErrorV1`, which the outer source-snapshot retry interpreted as fixable by recapture. Existing-artifact mode does not rebuild that component, so the retry cannot repair its host/guest contract.

The existing-artifact entry point now produces a terminal refusal retaining the full freshness or contract verdict and a normal `repo dev playground <variant> <renderer> <profile>` rebuild command. Managed compilation retains its authenticated retry. No serve, build, launch, cache, or mount operation is added by the refusal. Neutral JSON mode cases and an independent SQLite query check the retry decision, with an explicit outer churn test checking one attempt and zero retries.

The focused `repo test-file` run is in progress; the first attempt was cancelled while waiting for capacity because it had captured a snapshot before the implementation and final regression case were complete.

Focused verification: `repo tools exec --light bun -- test ./<host-stale test file>` passed 4 tests and 48 assertions, including the neutral mode fixture, SQLite oracle and the one-attempt outer churn check. The managed `repo test-file` remained queued for memory capacity and was cancelled after the direct run succeeded; it did not execute.
