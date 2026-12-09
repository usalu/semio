# Staged handover sleep recovery proof

The ticket-only `warden-handover-integration-recovery.patch` derives from the rebased staged patch. It catches a rejection from the ordinary post-tick sleep port and uses a separate 100 ms timer before returning to the loop. It does not remove or rewrite the authorization fence, cancel the candidate, or drop the lock on that error. The live source and running service were not changed.

`warden-revocation-recovery-check.mjs` injects persistent sleep-port rejection while a failed authorization-fence removal keeps a candidate potentially authorized. It checks unchanged fence bytes, an advancing on-disk state heartbeat, continued samples, lock retention, bounded sleep-call count over 200 ms, and a real test-owned IPC contender being refused. The other existing delayed-revocation cases are retained. The test is observe-only and scratch-directory scoped; its child and signals are test-owned.

- Before the recovery patch, run `20261209T200036836Z-45122-c0bhq0` failed because the owner stopped ticking.
- With the recovery patch, run `20261209T200136498Z-47223-u7dgls` passed all five cases, including repeated sleep failures and heartbeat advancement.
- Previous staged actual-loop boot and fencing/race cases also passed with the recovery patch: runs `20261209T200150374Z-47847-12cgyq` and `20261209T200150368Z-47846-hdcujz`.

This is a narrow sleep-rejection proof, not a proof of all outside-tick failures. For example, an exception from `ports.now()`, `replacement.poll()`, or another uncaught operation outside the protected tick can still leave the owner retaining its lock while heartbeats stop during revocation cleanup. Handling arbitrary failures safely requires a separately designed outer recovery boundary or supervisor protocol that preserves fence state, avoids retrying partially committed transitions, guarantees backoff, and continues observational heartbeats. Timer/scheduler failure, process death, immutable publication, real enforcement, and cross-platform behavior remain unproved. The staged patch is not deployment-ready.
