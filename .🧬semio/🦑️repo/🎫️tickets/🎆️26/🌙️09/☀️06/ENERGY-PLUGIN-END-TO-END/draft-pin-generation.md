# Draft attachment pins follow the persisted draft

Updated 2026-12-30 at 19:31 UTC.

Two controlled interleavings exposed a shared holder key scoped to user, document and operation ID. A new draft using the same operation ID lost its pin when older cleanup finished. Concurrent insertion also had no way to reclaim the losing writer's pin independently of the winner. Both cases failed under the neutral fixture and fake-indexeddb in run `20261230T192529106Z-39180-qkote5`.

The durable outbox now generates one slash-free key for each blob-bearing insertion and persists it in the strict draft transaction. The schema requires a pinned row when the field is present. Adoption carries the stored key across writers. Acknowledgement and scoped discard read it from the exact selected row. A concurrent duplicate releases its own speculative pin once the strict transaction establishes it lost. The installed predecessor's slash-delimited pins still resolve for its existing rows. The new key has a distinct namespace from that predecessor's pins.

The late-cleanup test uses the real browser blob store with a zero-byte evictable-cache budget and the existing BLAKE3 fixture independently checked with Noble. It reads the exact bytes after old cleanup, confirms the adopter sees the same holder, and confirms the asset is evicted once the last draft is acknowledged. Other tests cover the concurrent duplicate, storage-retained and throwing release retries, exact scoped discard and Ajv validation of row shape.

| Check | Run | Result |
| --- | --- | --- |
| Predecessor coexistence, recovery and real blob interleaving | `20261230T193048129Z-51841-apgop8` | 15 passed, 111 assertions |
| Mounted durable outbox and scoped discard | `20261230T193127909Z-53596-m6zyy0` | 19 passed, 61 assertions |
| Independent draft identity fixture | `20261230T193340987Z-59604-nfbpt7` | 5 passed, 16 assertions |
| Independent SQLite fixture | `20261230T193303128Z-57709-veyech` | Generation and duplicate isolation verified |
| Copy isolation | `20261230T192941792Z-49249-w7wai8` | 1 passed |
| Independent blob owner | `20261230T193105145Z-52628-wd7lr0` | 18 passed, 93 assertions |
| Worker and actor integration | `20261230T193048129Z-51842-fmbi34` | 85 passed, 662 assertions |
| Current source publisher | `20261230T192951990Z-49671-ay4tkj` | TS and Rust channel 29 |
| Pages predecessor file hashes and candidate presence | `20261230T193105133Z-52627-ucqghx` | Installed predecessor matches, candidate absent |

The subsequent recovery change journals current writes and releases across separate commits. [Current restart recovery](draft-pin-restart-recovery.md)

At this checkpoint, the pinned-blob and draft databases still committed separately. A stopped process can leave a pin before draft insertion or after row removal. Existing sign-out bulk removal also needs durable pin cleanup. [Recovery audit](outbox-generation-pin-recovery-audit.md) The actual predecessor can still remove a physical row it previously knew by operation ID, as the coexistence fixture demonstrates. The mounted key protects a newer holder but does not confer authority over an installed predecessor's row deletion. A detached v1 journal visibility test exercised the exact installed predecessor with fake-indexeddb. Indexed adoption, removal, count and clear did not touch the unindexed string-key journal row, and numeric draft sequence allocation continued. The native browser crash and lease protocol remain open. [Journal visibility evidence](outbox-v1-journal-visibility.md)

The paired browser-upgrade run requires genuine optimized candidate output.

Session `70311` remained queued for native capacity at 12,375 seconds. That build has yet to yield a current immutable source receipt, optimized descriptors, candidate, or browser receipts. The Pages checkout is still serving as the predecessor for upgrade verification.
