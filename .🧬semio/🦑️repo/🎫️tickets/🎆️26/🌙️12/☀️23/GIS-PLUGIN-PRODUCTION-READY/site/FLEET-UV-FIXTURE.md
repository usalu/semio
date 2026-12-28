# Fleet UV claim lifecycle fixture

The test imports a missing JSON corpus. Its contract enumerates the Cartesian product of `before`, `after`, and `release` with cancelled and uncancelled signals. `before` and `after` reject on cancellation; `release` remains accepted in both states, allowing independent cleanup. Added all six rows as a language-agnostic fixture. The consuming test independently checks each expectation against SQLite and the port, including the before-stage output count.

Validation: the targeted cancellation test passed through `repo tools exec --light bun -- test`, with 18 assertions and two other tests filtered out.
