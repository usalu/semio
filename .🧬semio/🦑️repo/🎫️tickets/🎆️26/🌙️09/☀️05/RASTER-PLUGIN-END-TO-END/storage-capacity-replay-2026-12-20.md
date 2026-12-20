# Detached Storage Capacity Replay

`storage-capacity-replay.ts` constructs an in-memory synthetic committed parent and a closed-schema compiler-state reservation with the supplied child extent charged as allocation bytes. It calls the actual `readNativeStorageDataV1` and `nativeStorageEventV1`, with an independent in-memory SQLite arithmetic oracle. Synthetic child identity and maximum physical size are placeholders; no live journal or private rows are read or written.

With capacity 17,178,861,568 and used 12,382,699,520, available capacity is 4,796,162,048 bytes. The requested 12,349,079,552 bytes exceed it by 7,552,917,504. State and event schema validation took 0.600 ms; the actual event validation and throw took 0.574 ms and returned `Native storage capacity exhausted`. The input state remained unchanged. This measures a detached pure call, not real journal transaction, filesystem or contention latency.

Command: `repo tools exec --light bun -- <ticket>/storage-capacity-replay.ts`. Run `20261220T083835242Z-97997-4zmiq8` exited 0; repo reported its installed contract mismatch while still executing the tool.
