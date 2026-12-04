# Snapshot Lease Bootstrap

The snapshot lease imported `processPidExistsV1` from a nonexistent `identity/🫀️pid-existence/🟦️.ts` submodule. The existing `identity/🟦️.ts` already exports that exact function and was already imported by the lease for PID generation-aware identity operations. A bounded scan of repository library and process code found no other imports of the nonexistent path. The lease now imports all three functions from the existing identity module; no liveness or PID reuse semantics changed.

The PID reuse regression failed to load under the held working repo before the fix, then passed against the fresh live repo using `repo tools exec --light bun` (3 assertions). The scenario table also passed against its independent Python evaluator (7 assertions). These commands exercised fresh live bootstrap; no compilation or heavy build ran.
