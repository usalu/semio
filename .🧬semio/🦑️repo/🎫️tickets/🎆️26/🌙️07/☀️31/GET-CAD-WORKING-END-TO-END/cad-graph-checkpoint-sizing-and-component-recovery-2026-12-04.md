# Graph retry sizing and component recovery

The latest Dev graph working set reached 598 owner checks. It restored 540 owner checkpoints and verified 2,209,787 memo rows. The normal Dev launcher remains live and the memory warden has suspended it in the latest observed sample. Port 6020 remains closed. The authenticated Hub successor still waits for the resident graph generation.

A retry could restore an invalidated checkpoint, correctly reject its source facts, and then discard its previous row count when choosing how to rediscover the owner. The loader now passes the larger available row count from its memo or recovered checkpoint to the existing heavy-owner selection. The count is only a sizing hint. The operation must establish fresh facts through the existing observation and validation path.

An exact evaluator of the production observer reproduced a fresh discovery call with no size for a stale 64-row checkpoint. The same check passed after the change, returning fresh facts and receiving size 64. The new neutral regression exercises sizes 0, 6, and 64 against a SQLite oracle. The full graph inventory and repair suites are queued through normal capacity admission in session 87329. The initial focused test process was ended before assertions by warden alarm `21226.68e41d0a@1796392782655`. The current resident graph run predates this edit.

Component recovery owner 80246 ended after its Repo preflight child 98636 was killed by the memory warden. Alarm `98636.24a5bfa5@1796392517217` records 304 MiB within a 1,051 MiB grant. The component producer and private continuation did not start. New component recovery session 37732 waits for Hub successor 17154 and native Engagement owner 20422, then checks the normal preflight and source custody.

Native Engagement remains in the third admitted Cargo attempt without an executed-test census. The Windows preflight successor is still waiting for its exact predecessor to expire unsubmitted. The Linux watcher is still waiting for an authenticated physical cache sample.
