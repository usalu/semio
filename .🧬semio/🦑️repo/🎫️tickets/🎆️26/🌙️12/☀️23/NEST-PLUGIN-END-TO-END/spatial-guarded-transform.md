# Atomic guarded 3D placement publication

`ChangePlacements` is a single guarded batch of expected/replacement placement pairs. It verifies all keys, expected rows, target admission and poses before producing one placement diff. Empty and unchanged batches do not reorder the document. Forward and inverse encoded operations are checked against the one-item gesture footprint before admission; the inverse is one batch. Key lookup and duplicate detection use ordered maps/sets, and sorting compares borrowed identifiers.

Keyboard move, rotation, pin and unpin actions publish the batch against the document observed at dispatch. Streamed gestures retain the lightweight move leaf during hold and wrap final publication; staged copies require expected absence. The guard prevents changes between that observation and mutation admission from being overwritten, but does not detect solver preview staleness predating dispatch. The separate solver base-revision gate is being implemented by the coordinator.

The language-neutral fixture and independent SQLite transaction check pass grouped success and peer conflict rollback. Native regression tests cover conflict, undo and empty/unchanged batches, and editor tests have been updated for the batch. Affected Rust files pass parse-only; no independent native build was started.
