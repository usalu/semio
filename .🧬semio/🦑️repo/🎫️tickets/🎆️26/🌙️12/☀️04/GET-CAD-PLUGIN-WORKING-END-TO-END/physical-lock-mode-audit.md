# Physical Lock Mode Audit

The physical lock backend requires an explicit `shared` or `exclusive` mode and refuses any other value with the observed closed-request error. The live scheduler store called `tryLock()` without a mode when its queue position reached one. Capacity status, snapshot lane collection and cache stage sweep had the same mismatch. These callers and their associated test holders now request `exclusive` explicitly; the backend remains strict.

This establishes a live-source cause capable of producing the Hub failure. The failed run used retained cut `b101cd645787` and its exact source has not been independently reopened here, so its specific call site remains unproven. The existing scheduler lock-contention suite uses a neutral fixture, Ajv, SQLite and real physical locks. A focused managed test invocation did not return after more than three minutes and was cancelled; it produced no test result.
