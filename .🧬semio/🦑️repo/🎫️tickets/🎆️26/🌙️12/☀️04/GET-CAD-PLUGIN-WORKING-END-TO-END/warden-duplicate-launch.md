# Warden duplicate launch

`ensureOnce` previously relied only on a fresh state receipt. A missing or stale receipt caused it to spawn a new Warden even when the lock was held by the live process that `tryLock` would honor. The log showed 436 duplicate lock refusals.

Both paths now call the same schema-validated PID and recorded-birth check. A live holder stops the redundant launch after the existing fresh-state fast path; dead, invalid, or reused holders still take the existing recovery path. The existing empty-birth fallback and handover behavior are unchanged.

The schema-backed neutral vectors were checked against an independent SQLite rule. The real Bun tests passed 2/2 focused lock cases and 1/1 existing handover case using `check-warden-lock.ts`. No daemon was restarted or signalled.
