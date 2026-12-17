# DIN 16798 repeat replacement

Run 20261213T024559828Z-19677-r600q3 restored the multi-schema field cohort; independent Bun inspection/effectiveness run 20261213T024618658Z-23619-ue2ioo passed. Run 20261213T024746025Z-43122-vlik15 observed the cohort missing again. Current GraphQL, JSON and TypeScript snapshot owners have replacement inode birth times 02:47:29.242, 02:47:38.969 and 02:47:38.947 UTC respectively.

Read-only inspection of the local state.ckp directory and typed columns, using the repository checkpoint schema, found current file rows for these paths at checkpoint 02:50:40 UTC. Their origin was g1-server and HLCs 1796989241756-000000-g1-server, 1796989241758-000000-g1-server, and 1796989241762-000000-g1-server. All three recorded SHA256 values exactly matched live reverted bytes; none of those path IDs was in that checkpoint's queued-winner table. The origin labels the recorded content version and does not prove which actor performed the later filesystem replacement. The bounded conflicts receipt was last updated 00:58 UTC, and held-stale had no DIN16798 match.

The checkpoint contained approximately 119,322 other queued path IDs. A local put is not proven durable or converged merely by reading it after a guarded write. The public quarantine command is origin-and-since scoped, without a path selector; there is no evidence that bulk quarantine or release of g1-server is safe. No replica mutation, source rewrite, quarantine or daemon restart was performed in this investigation.

The checkpoint header checksum and full payload SHA-256 were independently verified against the same open checkpoint file.
