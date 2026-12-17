# Native Graph Serving Head Checks

The lease-free retained reader now binds its response to the same generation named by the retained pointer, the copied head, and the mounted head. It rechecks those names before and after the read. The reader can still answer from a retained copy when the mounted store is unavailable. That result is stale, and its generation check cannot authorize report publication. A current report rechecks both the graph generation and the source authority before publishing.

The retained pointer and each graph head now use the native Workspace descriptor observer with limits of 65 and 4,096 bytes respectively. An oversized file is refused by the observer before copying its bytes. The fast path keeps its existing no-queue behavior. The adjacent 512 MiB boundary fixture now uses a sparse file instead of allocating that amount in the test process.

## Verification

- `20261217T065540387Z-78330-8sn3hq` reproduced the old mounted-head race. Rust returned the retained leaf as current after the mounted head moved.
- `20261217T065713000Z-79489-iuq9t0` passed eight native serving tests after bounding pointer reads and rechecking the mounted head.
- `20261217T065758503Z-80066-lrx0mi` showed that the generation check still accepted a copied head whose manifest disagreed with its generation directory.
- `20261217T065845217Z-80614-ke0426` passed eight serving tests and all seven independent SQLite cases after adding the copied-head check. The fixture used actual directory entries and the current Rust Workspace crate. It supplied a deterministic unavailable mounted-store port, and left the live-store test ignored.
- Final run `20261217T065935321Z-81166-y62edh` passed the same eight tests after verifying that a missing retained directory leaves the mounted route eligible. Scoped diff check `20261217T065935469Z-81167-rejcrq` passed.
- The signed executable observation `20261217T065344323Z-76714-c4u17s` confirmed that the selected generation still embeds the older backend declaration. The current-graph MCP call `20261217T065857056Z-80734-zwpn41` refused at native admission in 52 ms. The current worker contract matched, but the live directory-only storage schema did not match the binary's embedded declaration. No current graph was returned.

The native reading fix was exercised under a 384 MB reservation. No real graph was sealed or published. The installed reader, settled mounted store, and native Windows behavior remain outside the proof. Source review found a Windows directory backend and native byte-range leases, but the current graph backend selector has no Windows branch. That path needs native NTFS and live graph-reader qualification. [Physical serving proof input](graph-serving-read-probe.py)
