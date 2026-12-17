# Held Cargo discovery audit

Run 20261216T213705622Z-9155-r28vwh failed during component cut seal. The previous replay reported only the overlay root, and the scoped overlay was removed on exit; the surviving preparation files have hashes rather than the observation rows. Consequently the original failing row cannot be recovered. The overlay did run schema generation before the failure; this alone does not establish a cause.

Replay now reports the first failing operation and relative cut path with available stamps. If an added directory contains Cargo.toml, it identifies that actual manifest. Existing observation ordering, harmless additions and vanished path semantics remain unchanged. The bounded diagnostic keeps the existing limit.

Repo light run 20261216T220254113Z-57249-k8qz87 passed 2 tests and 53 assertions, including SQLite fixture oracle and actual cut projection. No native build was run.
