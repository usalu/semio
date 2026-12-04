# Native fleet worker memory

The native launcher now binds the shared-store Warden reader to its canonical executable. The regular workers report uses this reader for remote memory observations after the existing fleet store gate admits the store. A local Warden still goes through the existing process-identity and freshness checks. A valid local reading takes precedence over that origin's mirrored file.

The Rust reader uses the shared physical workspace boundary to list origin directories and read each bounded `memory.json`. It validates each record against the Mirror definition and its transitive references from the Warden's authored schema. It derives the origin from the held store path, preserves the last alarm when timestamps tie, and streams names and complete observations with the fleet deadline and cancellation. The reader retains the established 256 KiB per-mirror limit and the existing 512-origin, eight-reader bounds. The command validates each received frame against the closed fleet schema before publication and rejects duplicate or unbound rows. Replica authentication and tree comparison continue through their existing owners.

## Private fixture

The focused macOS worker linked the same Rust read implementation with the pinned compiler and the current first-party reader and validator libraries. Its SHA-256 is `5c395ba32b1c3a21f862e5381eb4489f101c442691378fbdbe5b93a8a354d7a4`. Its production-shaped invocation uses the authored five-second watchdog. Standard English and German `repo fleet status --section=workers` processes through the standalone seed ran against a private admitted store. They used an explicit test binding for the focused native worker and produced matching structured output and successful statuses. The full frontend was not relinked in this slice.

Eight tests passed with 105 expectations. The neutral fixture compares the Rust frames with the retained TypeScript reader, Ajv's independent schema validation and SQLite's age calculation. It covers future and absent records, equal alarm timestamps, bad and oversized records, invalid and server origin handling, exact scope and local exclusion, cancellation after inventory, symlink rejection and bounded inventory. The final paired fixture timings were 95 versus 126 ms for English and 97 versus 118 ms for German. These small-fixture end-to-end runs include worker startup.

## Live checkout

Six alternating read-only process samples returned the same 18 origin identities. All reached the five-second fleet reader deadline and reported the workers section as incomplete. None returned a complete memory mirror during this sample. Retained wall times ranged from 5.85 to 7.29 seconds, and native-bound wall times ranged from 5.47 to 5.62 seconds. The profiler confirmed the native route through the explicit test binding. The elapsed times describe partial results only.

## Source boundary

The locked offline Windows MSVC unit graph resolved the new leaf and its direct CLI edge. The physical source audit counted two inputs, 103,556 bytes and 105 active lines for the worker-memory leaf. The CLI with cached compiler outputs used 184 files, 2,846,069 bytes and 17,812 active lines. Both stayed within the existing source limits. Windows runtime execution was outside the verification.

[Focused launcher](./verify-fleet-worker-memory.rs) · [Pinned compilation driver](./compile-fleet-worker-memory.py)
