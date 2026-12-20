# Signed Pointer Persisted Stages

The signed pointer contract suite failed to load because `strict.mjs` imported the absent `acceptedPersistedStagesV1` from `socket.mjs`. The shared predicate now requires a Persisted stage and at least one Applied outcome, all Applied outcomes being Accepted. The ordinary persisted batch route uses the same predicate and requires a nonnegative safe-integer batch ID, matching the strict committed-witness route. Socket, document and actor checks remain intact.

The six files from the failing managed suite passed 9 tests and 73 assertions, including the numeric-batch SQLite oracle, rejected/transformed outcomes and foreign/replayed witness cases. The scoped signed fixture process/cut exchange passed 6 tests and 45 assertions. No full build or browser journey was started.
