# Host-capacity sweep after activating the idle release (reclaimHostGrantV1)

Ran all 52 `*.test.ts` files (40 under `process/build/host-capacity`, 12 under `repo/library/build/host-capacity`) with bun directly, `--timeout 60000`.

Result: 183 pass, 2 skip, 3 fail. No failure is caused by the newly active idle release.

| Failure | Cause | Release-related |
|---|---|---|
| `warden/tests/runaway` x2 ("Ticket artifacts required") | Test needs env `SEMIO_TEST_ARTIFACT_DIR`, which the bare run did not set. With it set: 4/4 pass. | No |
| `disk-watermark/tests/handoff.test.ts` "escalated compact hands off only while hard pressure persists" (expected "host", got "compact") | Disk-watermark controller (no memory gate or grants involved). Peer or pre-existing change in the disk controller or its handoff fixture. Not fixed (unrelated). | No |

No gate or decision changes were needed; the reclaim cases and oracle are unchanged.
