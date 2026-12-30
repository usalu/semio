# Descriptor input-change diagnostic

The active run `20261227T010911823Z-86607-sax67u` records inherited stdout and stderr and an empty local output log. At inspection its run receipt remained running and unverified. A read-only scan of recent local run outputs did not find the reported task-level cause. The reported text is the Nx failure-tail classifier’s general inputs-changed verdict, not a file path; it is insufficient to identify the native task or distinguish an immutable snapshot discrepancy from a live generated overlay.

The repository has native retained-source verification and source-boundary checks, but the available receipt does not identify which produced the refusal. Recovering the first path requires the actual inherited terminal transcript or an owned task diagnostic containing it. No build was started, no process was cancelled and no source was changed.
