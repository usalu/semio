# Replica Convergence and Layout

## Local Replica

The local worker is `g1-m17`. Its old daemon was live but had lost shared-source trust and had a pending code version blocked by a store-call deadline. The pre-restart status sample showed sync enabled, a reachable store, an unknown outbound count, and the reported server journal cursor roughly 3.9 million events behind. That sample belongs to the old process and is not a measurement of the new daemon’s backlog.

Before restarting, I made a local archive of 32 Layout, signed browser, and Rust reclaim files. The archive was read back and checked byte-for-byte against its SHA-256 manifest. The exact old worker received SIGTERM while its LaunchAgent was verified running with `keepalive`. The LaunchAgent started a new worker. At 02:15:21 UTC the new worker had a one-second-old heartbeat in `follow`, store status `ok`, and code prefix `67b1f3b6e32c`. All 32 files still matched the pre-restart manifest. The private backup is under `🗑️generated/replica-reconnect-1796954993241550000.tar.gz`.

The new worker has not verified shared-source trust. Its log reports `store-ahead` and rejected journal envelopes. The inspected server record has an extra `kind` field that the local closed schema refuses. AJV confirmed that `kind` is the only schema difference for that sampled record. No events were modified. The worker-specific snapshot directory was empty and the bootstrap archive offered no established safe replacement path that preserves the local work. No worktree replacement, forced repair, conflict acknowledgement, or Git mutation was performed.

The published conflict ledger returned 192 historical losses for this origin and none in the sampled preceding 24 hours. That ledger cannot prove the absence of pending conflicts. The current native files checked using `repo claim who` had no other active claim. Those observations and the matching file hashes do not yet establish fleet convergence. [Rejected event evidence](./replica-event-shape-2026-12-11.md)

## Layout

The nested Rust reclaim inventory now correlates the kernel mount table, backing images and declared shard layouts and rejects unknown or ambiguous mappings. The transaction core acquires every child lease before detach and reconciles every attempted detach in reverse order before releasing leases. Four focused Bun tests and 40 assertions passed (`20261211T021449485Z-62909-a9srp0`). The strict parent already uses nonforced detach. The child integration draft remains local while shared-source trust is unverified. No real mount was changed.

The signed browser producer’s current source cut and byte receipts live only within its owned build and service lifetime. The existing Hub retained claim authorizes release model builds only. Six launch-path tests passed, and the missing-input check failed closed. No unowned file path or old publication was substituted. [Signed publication ownership](./signed-publication-owner-2026-12-11.md)

At 02:15:20 UTC the build warden reported 4.95 GB free against its 14.50 GB admission floor. Current-source React, WGPU, and signed Hub end-to-end runs remain pending.
