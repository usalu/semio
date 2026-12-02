# Durable Journal Reply Transfer

The DB journal now retains an actor-committed receipt instead of cloning its two String backings during an ordinary poll. A separate selected original effect transfers that exact receipt to the coordinator's resident output slot, reporting one Work and the inline state and output copy. The coordinator retains the original receiving frame across pending grants and Construction settlement and preserves a compound refusal. A resolved commit takes precedence over a later cancellation request.

The independent DB actor law checks zero Work, insufficient copy stock, unchanged original digest pointers on denial, the exact paid receipt, and the same pointers after transfer. Native checks are pending. The existing generic actor future poll and NotSubmitted canonical verification are still separate unfunded operations; this change does not price them. The post-transfer visibility commit is also a separate coordinator step.
