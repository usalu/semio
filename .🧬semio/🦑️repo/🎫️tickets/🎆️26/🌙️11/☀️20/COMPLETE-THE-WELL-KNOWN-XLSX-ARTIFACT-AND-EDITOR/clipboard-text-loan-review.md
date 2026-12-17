# Retained plain-text loan

The isolated `🗑️generated/text-loan` cut extends the exact staged RawPacket, BorrowedPacket and ActionPacket inputs recorded in `inputs.json`. It selects the original `dslText` through the already-scanned field reader only in the Text phase, checks original fragment and issuer, and lends a transient `&str`; it does not copy the fragment or restart its scan. Fragment and text selection receipts are subtracted before each child reloan.

The separate `text-rows.rs` adapter calls the actual existing `FundedClipboardRows::new` and `step` against each transient text loan. `TextAction` owns both the parser and source-bound ActionPacket, latches cancellation, retires the TSV owner under `RetainedCloneClose`, and only then closes the packet and original argument source. Completed rows are exposed by borrow. Parser refusal remains typed and carries the combined selection and parser progress.

The executable source-level law passed receipt-subtraction and ordered-close checks; it does not execute the real native effect, parser or retirement. The complete candidate has not been typechecked, mounted, or tested with real cancellation. The native package module export, actual editor integration, downstream typed classification and publication remain open.
