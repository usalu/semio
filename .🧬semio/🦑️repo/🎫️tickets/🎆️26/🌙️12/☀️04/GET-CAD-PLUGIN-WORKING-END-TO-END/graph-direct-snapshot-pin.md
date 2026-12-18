# Direct graph startup from a pinned snapshot

The graph launcher had stripped the sealed group tuple from every start. A direct host started by a pinned immutable snapshot therefore entered the ordinary tooling promotion path while its client still held capacity. It could also start under a different implementation from the requested service identity.

The direct route now passes the complete tuple only for an authenticated snapshot-origin receipt, matching source digest, canonical store root, UUID token, valid group and door digests, and a requested host implementation equal to that door. Required launchd and launchd plist environments remain stripped; the trampoline verifies the group and takes an independent pin. All client capacity, lease and invocation keys stay stripped. Invalid inherited pins are rejected before promotion or drift; valid pins bypass drift checks.

Nine language-neutral cases were evaluated through the exact production helper in a bounded Node VM and independently against SQLite. The Bun regression and schema are beside the host tests; trampoline ordering is covered in its custody test. The requested `repo tools exec --light bun test` entered tooling publication and waited for 2048 MB; the owned test run was cancelled before it started. No live graph or other process was signalled.

The lightweight `repo <ticket>/check-graph-direct-pin.ts` runner subsequently passed all four real Bun files: direct-pin 1/1, launchd 16/16, client-kill 4/4, trampoline custody 2/2.

The initial door promotion’s eager all-kernel promotion was inspected separately. It forces each kernel through promotion even when its own fresh-pointer verdict would skip drift checking; group coherence compares shared captured paths and does not establish freshness of kernel-only paths. Deferring it to the later verdict loop would change freshness behavior, so it remains unchanged.
