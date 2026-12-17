# Native Signature Preflight

No high-confidence cross-crate type or API mismatch was established by the read-only inspection. The staged storage candidate defines and re-exports `NativeFolderBlobReader` and `open_blob_reader`, even though the corresponding live source does not. The inspected staged KernelPool, ProgramBridge and Shell archive signatures and exports align. The queued native check is still required; no build was started.
