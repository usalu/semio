# Correction to Lag Measurements

The readiness gate's `readyReplicaBacklogV1` reads `queue.checkout` from the worker attestation: queued paths affecting the checkout, excluding `.git` and virtual index entries. It waits while any such paths remain to avoid building a half-applied tree. The user-facing refusal calls them fleet events, but the code describes queued paths.

The earlier reports compared a readiness count of 98 or 115 with sums of `behindEvents` from the per-origin journal cursors. These are different measurements and cannot demonstrate a decrease in the checkout queue. The earlier conclusion that the readiness backlog fell from 115 to 15 is withdrawn. The per-origin counts did change, but this alone neither proves nor disproves checkout progress.
