# Law: only the holder census asks who holds a file

Check: `sh apply.sh`. Apply LAST: after `mesh-unread-43`, r5-6 and `holder-callers`.

No product file outside `🔎️holder-census` calls `lsof` or `fuser`, or lists `/proc/<pid>/fd` or `maps` (the orphan count of the test runner is named: its own descriptors of one process it started). Python `re` is the oracle for both patterns.

Run in the copy with only `holder-callers` in: the hits left are 8 in r5-6's files and 1 in the mesh sidecar (`mesh-unread-43`); the `/proc` rule has none.
