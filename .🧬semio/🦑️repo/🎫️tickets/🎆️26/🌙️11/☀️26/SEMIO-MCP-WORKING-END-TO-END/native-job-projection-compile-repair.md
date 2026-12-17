# Native job projection compile repair

The canonical build of immutable cut `b87193a78a43` restored 50 local compiler units. Its first Rust error was E0599 in the job failure projection, before the cache-store observer was reached. The projection had called an absent accessor on `OriginalNativeReceivingOutcome`.

The typed failure projection now borrows its output directly from the original call result. A successful call supplies its stored value. A failed call supplies only the value it actually retained in `NativeCallFailure.output`. This is the same borrowed-result selection already used for the native retirement projection. No callback is replayed and the result or independent errors are never moved by projection.

The typed frame fixture exercises a successful call, a failed call with retained output, and a failed call with no output. All three expected field orders match SQLite. The Rust projection and regression parsed with the pinned compiler. The next canonical install will check the Rust interface under the complete build. No linked Rust test or gateway run is claimed for this repair.
