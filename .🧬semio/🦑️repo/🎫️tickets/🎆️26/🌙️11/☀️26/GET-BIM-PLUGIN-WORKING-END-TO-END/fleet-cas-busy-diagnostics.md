# Fleet CAS Busy Diagnostics

The cache-host collector already returns a bounded lock holder observation when available, but the fleet collector previously discarded it while generating the signed failed-class result.

The result schema now admits `casLock` only on a failed `content-store` class. An observed record contains a 32-bit process ID and the nonnegative heartbeat age in milliseconds at observation; absent or invalid facts become an explicit `unknown` observation. The existing generic failed refusal and class state remain unchanged. Other collection classes do not add fields. Collection, lock acquisition, timeouts, admission, and eviction are unchanged.

The normal fleet collect status text renders the observation in English or German. The shared language-neutral fixture covers present, absent, malformed, and boundary process IDs. The focused owner suite verifies signed round trips, signature tampering, actual status output, and independent Ajv and repository schema rejection for wrong classes, successful rows, item-level evidence, and invalid values.

The focused suite passed 30 tests with 3,447 assertions via the repository light Bun tool. The fresh repository typecheck captured snapshot sha256:3aec75d4cfda and selected 12 files, but was cancelled (exit 130) while waiting for a 4 GiB capacity grant behind active work; it has no verdict. The initial typecheck was cancelled after it became stale due to subsequent schema and CLI edits.
