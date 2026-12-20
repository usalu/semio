# Replica Cut Readiness

At 02:01:16 UTC on 2026-12-20, `.cache/f/replica-cut.json` existed for `g1-m06`, but its `wallMs` was 1797731845878 (approximately 01:57:25 UTC). The live policy requires a record no more than 30 seconds old and a two-second publisher heartbeat. The replica process had run for approximately 1 hour 52 minutes. This establishes that the local record was stale at that observation, not why publication stopped. `repo replica status` did not return during the check and was cancelled.

The documented `repo replica run --handover` replaces the running daemon; it was not run under the instruction to leave the daemon and service unchanged. No safe local recovery or fleet readiness was established. Use the local fallback until the fleet owner restores a fresh, valid live cut and readiness is verified.
