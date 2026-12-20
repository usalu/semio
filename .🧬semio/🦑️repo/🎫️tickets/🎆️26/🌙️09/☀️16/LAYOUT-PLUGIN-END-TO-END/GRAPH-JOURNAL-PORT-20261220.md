# Graph Journal Observation Port

Graph format initialization constructed a `NativeStorageObservationPortV1` without forwarding `withJournal`. Both journal presence observations then attempted to call the absent method. The port now delegates to the original image's journal operation while retaining the existing exclusive writer proof and observation checks.

The focused source-structure regression failed before the change and passed afterward. The existing graph-format suite passed nine tests and 250 assertions, including independent Python and SQLite oracles. No live graph initialization or heavy build was run by this investigation.
