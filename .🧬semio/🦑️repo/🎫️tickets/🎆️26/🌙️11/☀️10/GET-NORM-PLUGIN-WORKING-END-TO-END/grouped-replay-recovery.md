# Grouped Replay Recovery

Replica conflict loser `362cd5e27380bf894cc39a2f436152608e55e91be8559f253f91c29b0c0a5220` contained the complete gate, including HTML readiness and three-batch verdict handling. It and readiness test loser `49519842eebe3ca689a018482d6e3f9f3406359ed39204efcef1c5083921cc6b` restored only the missing live changes; `grouped-replay-recovery.patch` preserves those hunks and the held-copy launcher integration.

The launcher prefers the two local files in `🗑️generated/gate` after verifying their fixed SHA-256 values. If neither exists it loads the live ticket modules; a partial or modified held copy is refused. The existing launcher path and shell remain in use. Both live and held implementations passed the same 22 isolated tests and 68 assertions, including port, HTML response, three batches, retries, named verdicts, cancellation and cleanup. No browser, compile or publication was started by these checks.
