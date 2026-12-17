# Clipboard Placement

The live XLSX placement path now folds selected cells directly from the displayed worksheet's borrowed interaction selection. It shares the rectangle bounds with copy and cut, and avoids a selected-ID vector and per-ID string clones on paste. Explicit targets, pinned/navigator worksheet selection, ignored off-sheet or malformed IDs, noncontiguous selection bounds, and the fallback to the displayed sheet's A1 keep their prior behavior. The live neutral worksheet routing fixture also covers out-of-order cells mixed with invalid and off-sheet IDs.

Eight placement cases and the new live fixture matched openpyxl. The staged reserved action cursor retains the first anchor and position member under original Work, preserves missing and null distinctions, and reuses the same placement rules as the synchronous helper. Nine ordered action cases passed independently in SQLite. An isolated worker patch receives the typed metadata after successful fragment decoding, maintaining the existing order of malformed-fragment and malformed-placement notices. The kernel patch passed its live-base apply check. The staged reserved worker remains uncompiled and unmounted.

The managed clipboard test was started on sealed source digest `eddd30347a3e` with the live placement code. The latest worksheet routing fixture was added after the snapshot. Its independent check passed, and the Rust test for that new fixture still needs to run. The verified source and fixture checkpoint at `🗑️generated/paste-placement/placement-cut.tar.gz` has SHA-256 `ed5a19ab8b791a53d6bbcbb1fd5d3c049d3ebb50d00413a595876ee06e4077cb`.

[Placement audit](📋️active-placement-audit.md) [Clipboard input worker](clipboard-input-worker.md) [Capacity adoption](📋️capacity-adoption-audit.md)
