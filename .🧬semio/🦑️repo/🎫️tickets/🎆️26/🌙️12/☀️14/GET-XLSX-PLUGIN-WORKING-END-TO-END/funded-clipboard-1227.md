# Funded clipboard collector integration

The previously dormant funded clipboard input and row collector now consume the live bounded TSV action parser, map grammar refusals into the clipboard error contract, and mark the parser state and grammar actions as leaf-retirable. The collector tests are registered with the clipboard law target. Their paged-byte read uses the current paid `PagedList::get_source_step` API rather than the removed contiguous-source method. No clipboard routing or mutation path was changed in this slice.

The neutral `funded-input.json`, `funded-rows.json`, and `funded-dense.json` laws cover input admission, source custody, denial, multibyte and dense fields, paid work, collected rows and incremental cancellation/retirement. A live full native target has been delegated to the coordinator after parent-module registration; compilation and runtime results are pending and should not be inferred from this source audit.

The independent pandas TSV reader matched the funded rows and dense neutral fixtures (`funded-clipboard-oracle.py`). This verifies expected fixture values only; it does not execute the Rust collector.
