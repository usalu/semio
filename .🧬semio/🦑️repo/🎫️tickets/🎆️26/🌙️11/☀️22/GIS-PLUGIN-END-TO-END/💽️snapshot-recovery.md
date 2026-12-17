# Snapshot Recovery Alignment

The live snapshot collector read the removed sparse-image watermark policy before considering any cleanup. It now uses the existing same-device lane and checkout recovery route directly, retaining the pressure, quiet-time, cancellation, mount and lease checks in the existing owners. No production `watermark.floor` or `sparseImages` references remain in disk recovery.

A focused check compared same-device selection with SQLite for equal, different and unknown devices. It also checked that no lane is pruned when the free-space target is already met. All cases passed.
