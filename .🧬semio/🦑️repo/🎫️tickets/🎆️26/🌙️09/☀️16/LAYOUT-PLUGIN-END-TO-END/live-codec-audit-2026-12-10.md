# Live Runs And Original Query Audit — 2026-12-10

Source-only inspection around 15:49 UTC; no build, test, deletion, or process termination was performed.

## Live Runs

The Width receipt 20261210T140128249Z-31710-i1zq5p and React Package receipt 20261210T141811795Z-75601-sqbpqg remain running in capacity admission, each requesting 3,328 MiB. Width last reported host swap pressure; neither produced a new mounted result. The initial DB test-file ticket log records failure before Rust compilation due to nested capacity requirements, while its run.json still reported running at inspection. It never routed the core unit file and is not a native pass. The separate direct core, Log and Hub handles could not be tied to completed results in the scoped receipt search. Consult their owning process handles for terminal status, not the empty generated logs.

## Original Query And Registry

The current Layout query downcasts to the declared snapshot type, bounds the scan, rejects duplicates, distinguishes explicit missing, and parses only the canonical lowercase BLAKE3 form, consistent with the retained Package request. The unit test ImageLink literal matches the inspected schema fields and the empty snapshot constructor returns the expected value. document_codec_bindings returns the declared codec. No definite constructor, method, or borrow compilation failure was established by inspection; no Rust compilation was run.

The changed registry equivalence now compares original_query pointers. A plain native codec with None and an otherwise identical Layout declaration carrying Some are conflicting registrations in either order; register_document_codec_for_app constructs the plain codec. This is a concrete change in collision behavior, not proof that the production startup currently performs both registrations. An actual assembly regression should exercise repeated identical query registration and both plain/query ordering paths before relying on compatibility. Duplicate-query and conflicting-query cases should also preserve the original owner.
