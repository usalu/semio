# Puzzle guest geometry, checkpoint and original stock

## Geometry and checkpoint execution

The tests used the retained December 1 core SHA-256 `6e989e69789e4a37af57ebc3cf8d04263a5472342968c52cd4e72cb3a0f495cd` and the JCO-generated bridge. They exercised true Puzzle editor actors in Node with JSPI. Browser rendering and the final Rust source are separate checks.

Puzzle 3D `translateSelection` moved one actual object by `(4, 0, 0)`. Its canonical edit is one `drag-selection` operation with the exact source object ID. The initial probe expected a `move-object` row and failed despite valid production output. The corrected probe checked the authentic app event and decoded SPR. The independent SQLite replay evaluated the original `(1, 0, 0)` and the actual retained `drag-selection` row against [the neutral fixture](guest-translation-law.json). The replay produced `(5, 0, 0)`, and Original closure completed.

Puzzle 5D `commitCheckpoint` and `checkoutCheckpoint` completed as real typed operations. Both named the same checkpoint in the read-back document log and decoded SPR. The first unmodified bridge run acknowledged retirement but left Original open. A diagnostic run drained the post-retirement `more-work` turn to idle. The first close still left Original open. The next close admitted a finite successor stock and succeeded under the same Original identity. A further diagnostic run admitted successor stock before instance retirement and passed the first close. This variation is why the worker regression fixes the grant boundary deterministically.

## Production bridge and transport

A generated-worker test with the real `ShardRequestTransport`, kernel stock and component bridge crossed the close budget's low-water mark on the first guest context retirement step. Before the bridge edit, the actor closed with one stranded live source. The SQLite model proved the initial stock cannot fund the second close but a successor can. The bridge now applies the existing stock succession between paid context close steps. A new tenure resets the empty-turn observation. The transport authenticates successor requests against the exact generation-bound closing admission after active routing has been removed. The full generated succession suite passed 5 tests with 16 assertions. The focused transport suite passed eight neutral authority cases. [Transport tests](succession-transport-2026-12-02.md)

The current generated production bridge was then loaded with the same retained 5D core. The first `closeOriginal` call admitted finite successor stock 2 and closed Original 1/1 after post-retirement maintenance drained. Checkpoint `ck-89cfe9212e05b276` persisted in that run. No retry flag was used. This case verifies recovery with sufficient stock and a renewed close loop. The genuine blocked worker custody path and rendered browser still require separate verification.

## Current build

The native 2D and WASIp2 attempts hit ENOSPC while the workspace had over 127 GB free. The first attempts and subsequent retries reached the compiler or link-artifact creation. Available inodes fell from tens of thousands to zero in short windows. Removing two obsolete local intermediate caches recovered 46,979 inodes before the pressure recurred. The warm WASIp2 wrapper retries only after a genuine ENOSPC verdict and after the workspace has at least 24,000 free inodes. It preserves each failed compiler receipt and the current source hash witness.

The production bridge also passed 11 bootstrap and WIT-lowering tests with 85 assertions. All three English editor probes completed creation, undo and redo with the current bridge and retained core. Each persisted the exact history transitions, passed SQLite replay, and closed Original on the first close call after maintenance. The warmed WASIp2 chain is process `53955` and reached a third build attempt after two terminal ENOSPC receipts. The warmed native 2D rerun is process `17902`. The viewer matrix is process `92998`.

The current generated bridge also passed the real retained 5D checkpoint workflow when called immediately after retired ACK. No optional wake drain or close retry ran. The same Original 1/1 admitted finite successor stock 2 during its first close and returned `sourceClosed: true`. This matches the sequence used by the renderer's disposal route. The current-component verifier requires first-close success without optional diagnostic flags.

The pending-close worker and transport repair retains the exact Original and the module holder on an open close, and accepts a later dispose for the same generation. It prevents duplicate in-flight closes and foreign authority, and releases only after paid closure. The independent stock-return API removes the live admission without refunding resource capacity, so unrelated close events are not evidence that a retry could make progress. [Pending custody tests](pending-custody-2026-12-02.md)

## Retained Component Viewer Matrix

The production-generated bridge and retained component completed every viewer combination in 2D, 3D and 5D and both English and German. All six sessions returned `Original source 1/1 closed=true`. These headless sessions verified actor activation and lifecycle closure. They supplied no browser render observation.

The earlier native 2D and WASIp2 processes ended during intermediate artifact creation with ENOSPC. A later real Rust snapshot test relink resolved 64 direct native dependencies and still failed to load four transitive crate closures. Its current test result is pending. The separate schema-backed and SQLite lookup law passed all six cases.

## Retained Component Editor First-Close Matrix

All six 2D, 3D and 5D editor combinations passed in English and German using the production-generated bridge and the retained component. Each actor published the localized create label, completed create, undo and redo, exposed the exact persisted operation in the app log and decoded SPR, and passed independent SQLite replay. The first `closeOriginal` after retired ACK returned `1/1 closed=true` on all six, with no optional wake drain or close retry. The per-case receipts are `codex-guest-retained-{locale}-{dimension}d-first-close-dec02.log`. This extends the retained viewer matrix and covers normal editor closure independently of the current-source component build.
