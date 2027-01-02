# Snapshot publication and graph identity

The closed-manifest producer now translates a stream-pipeline AbortError back to the caller’s exact aborted signal reason while leaving independent I/O errors unchanged. Its existing `finally` removes the provisional file, and it still renames only after successful completion and the final abort check.

The packed graph-row iterator now inspects keys first and decodes the hash only for graph paths. The only live caller passes the packed table with `size`, `keyAt`, and `valueAt`; the graph digest still applies the existing graph-path policy. The materialized path and digest framing remain unchanged.

The real packed-manifest suite, using the coordinator’s read-only g1-m21 authenticated fixture preload without copying it locally, passed 3 tests and 16 assertions (`20270101T095529251Z-58670-g1o7n9`). It checked canonical JSON, graph digest equality, only expected hash decodes, abort reason, prior manifest preservation and provisional cleanup. A separate local run checked both string and Error reason identity and an independent file-system refusal (`20270101T095551894Z-59119-wgl16r`). No native build was started; actual fixture publication/custody remains the replica coordinator’s work.
