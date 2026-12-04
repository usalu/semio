# Warden Resume Race

The Warden currently writes a completed pause before SIGCONT, but a scheduler can read the prior open receipt before publication and sample the process after SIGCONT. Both readers now re-read once after this exact interleaving and accept only a completed receipt for the same subject, Warden and suspension after physical, identity and age validation. The validation clock may advance while elapsed accounting remains anchored to the scheduler tick.

The language-neutral fixture records the observed 9 ms boundary. Its TypeScript regression uses SQLite as an independent elapsed-time oracle. All 25 scheduler pause tests and two Warden tree tests pass. The focused Rust target is package `semio-framework-warden-pause`, test `protected_pause_receipt_requires_the_real_owner`; compilation was not run under the no-heavy-compile constraint.

Completion publication now reports refusal and retries three times before release; failed proof produces a diagnostic. After three failures Warden releases the process to avoid indefinite suspension, without inventing evidence: scheduler expiry may still occur when receipt storage remains unwritable. Tests cover failure ordering and PID reuse.

A deterministic successor handover test also reproduced a stale open receipt being rejected at the old authority check after the successor published completion. Both readers now retry a private completed receipt for the exact subject and same suspension when authority changes or the process is no longer stopped; a successor Warden identity is permitted only for that already-completed receipt. The complete scheduler pause suite passes 26 tests. Rust compilation remains unrun.
