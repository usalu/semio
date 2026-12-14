# Cache Delegated Refusal — 2026-12-12

The managed cache runner now records ENOSPC and EDQUOT from an individual delegated owner in the existing structured failures list, continues other owners, and retains successful delegation results. Cancellation and unexpected exceptions still propagate. The command returns its existing nonzero failure verdict.

The existing ENOSPC fixture and new EDQUOT, cancellation, and unexpected-error cases passed with the pressure-adoption fixture: 35 tests and 255 assertions. The tests used isolated fixtures; no real collector or service was started. Narrow limits were not run at critical storage headroom. The pre-fix suite failure was observed by the parent operator.
