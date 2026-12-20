# Readiness Catch-Up Detail

At 19:50 UTC on December 20, `repo fleet status --json --origin=g1-m18 --section=workers` reported a fresh worker heartbeat, state `waiting`, and a specific `replica-catching-up` refusal: 14,235 fleet events remained to apply before the dependencies stage could proceed. The same row carried the earlier green-adoption fault and attempt 417. This supplies direct evidence that the present stage is deliberately waiting for a consistent replica; the top-level `why-not-ready` message showed the retained fault but omitted this more specific refusal.

The count of fleet events is distinct from the total queued rows in a local checkpoint. Neither count alone proves all local edits are published or that the native stage will pass after catch-up. The worker's displayed hostname label is not the requested semantic hostname, and its status label `ok` is not proof that `repo fleet hostname apply` has run.
