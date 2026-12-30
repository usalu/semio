# Single-pass publication footprint

The active typed-operation publication path now advances one scalar ArtifactStoreGestureAccumulator per operation, encoding each sync-bounded operation once and collecting both edit admission and archive growth. The operation and edit byte limits are checked in their original order, and the gesture-wide row limit remains deferred until all operations have passed those checks. Empty and non-sync operations retain their existing accounting. Existing public for_gesture_iter and history_growth APIs remain available. The accumulator is a scalar stepping seam, not an already-funded resumable owner or a paged stock import.

A light source test and independent SQLite arithmetic oracle passed 1/1; a native unit test was added for archive arithmetic, empty state and byte-vs-row refusal ordering but was not run. No native compiler was started.

The typed-operation source had again acquired the two-pass calls during concurrent work. The single accumulator loop was restored around the live media and stream admission fields; the neutral SQLite/source law passed again. This remains a synchronous gesture traversal.
