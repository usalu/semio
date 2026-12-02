# XLSX Preview Retirement

The preview owns its payload, workbook Arc alias, vacancy overlap buffers and potentially a diagnostic string. Add an explicit retirement mode separate from ordinary overlap storage release. In that mode, transfer the diagnostic for controlled retirement, drain quoted overlap allocations, and transfer the payload and Arc only once all internal heap owners are gone. The caller must pay for fixed-size transfers, retire the diagnostic and payload using framework retirement, and release the Arc while its Store read still owns the snapshot. Reject further advancement and prepared handoff once retirement starts.

Verify with a focused vacancy test covering a retained diagnostic, two storage allocations, insufficient grants, closed scanning and reservation, and readiness after draining. Full mounted cancellation, constructor failure ownership and framework receipt integration remain separate work.

## Staged implementation and verification

`apply-xlsx-preview-retirement.py` checks exact, unique anchors in both live files before writing. It adds full retirement mode and transfer APIs to the vacancy cursor and preview, and inserts the focused Rust test from `xlsx-preview-retirement-test.rs`. The mode is distinct from ordinary overlap release, so a successfully validated preview still supports its existing handoff until full retirement begins. No production source was changed while the guest build is live.

`check-xlsx-preview-retirement.py` applies the transformation in memory and parses both resulting Rust files with the existing third-party tree-sitter Rust grammar. Both parsed successfully; this is syntax validation only. The Rust test has not been compiled or run. Apply the script only after source custody is confirmed, then compile and run the test via repo. The callers must quote all fixed-size transfers, settle the transferred diagnostic and payload via framework retirement, and release the snapshot alias while the Store read is alive. Constructor refusal ownership, mounted cancellation, and third-party semantic parity remain open.

### Vacancy close execution

`audit-xlsx-vacancy-retirement.py` applied the staged edit in memory and compiled the vacancy retirement code against the actual overlap sweep and its reserve delegation. The isolated test passed. It preserved the diagnostic until transfer, refused new overlap reservations after retirement began, refused a short release grant without changing the allocation, and released both allocations once fully funded. The test removes scan methods and supplies only the necessary owner fields as headers. It does not type-check the preview across the workspace, measure framework retirement receipts, or prove mounted cancellation.

The live vacancy constructor always initializes `ArrayGroupCursor.vacancy`. Its scan appends an owned formula group and anchor-path vector only in the alternate discovery mode. The vacancy close therefore accounts for its overlap allocations and retained diagnostic without retiring a populated discovery result. The preview still owns its typed creation and snapshot alias until the caller transfers and settles both under Store custody.

### Ownership-preserving worksheet transfer

`stage-xlsx-preview-transfer.py` stages a constructor that borrows and checks the workbook identity and range before transferring the worksheet authority or formula. The bounds check returns a static refusal at the retained boundary. Successful transfer clones only the shared Arc header and moves the original formula String. The existing mounted-prefix draft now uses this constructor. The staged native law also checks that malformed bounds leave both owners in place.

`audit-xlsx-preview-transfer.py` compiles the live authority logic, changed bounds logic and changed constructor with minimal domain headers in an isolated Rust test. The test passed. Different snapshot, invalid range, and missing formula preserved the outstanding owners. Success reused the exact formula allocation, Store snapshot pointer and worksheet part index. The test does not execute the full preview or verify framework receipts. The worker must quote the fixed transfers and close the retained owners on refusal. No live production source changed.

### Quoted preview transfer

The staged prefix now requests an explicit fixed-size copy quote once worksheet scratch storage has retired. The guarded worker exposes that demand to its caller, checks the live grant, then charges the ownership transfer and advances to vacancy. The separate transfer turn is excluded from worksheet lookup progress.

Both isolated transfer tests passed. A live scratch allocation barred transfer. A grant one byte short left the formula, authority and workbook alias untouched. The full quote produced one transfer and preserved the original formula allocation. A second transfer was refused. Both staged modules passed Rust AST parsing. Workspace-level grant accounting and mounted execution remain pending.

### Prefix close transfers

The prefix can now seal, drain scratch allocations, retire its weak lookup binding while a strong Store-backed alias remains, and transfer one original owned payload into an empty close slot. The payload can be a text allocation, worksheet authority, preview owners or the snapshot alias. A successful preview handoff also seals the residual prefix. The downstream owner must still settle each transferred payload before closing or relinquishing the captured Store read.

The isolated Rust harness passed all three tests. The new pre-vacancy close test verified an insufficient grant preserves the weak binding, exact transfer retires that binding first, the outstanding slot blocks another transfer, the worksheet and formula owners remain identifiable, and the original snapshot alias transfers last. The vacancy diagnostic and storage test is separate. Both staged prefix modules parsed. Actual mounted close scheduling and framework retirement receipts are pending.

### Original-source close adapter

`xlsx-array-prefix-close.rs` stages the original-source close driver over the actual framework APIs. It settles the retired prefixes, text, worksheet address, typed creation and shared snapshot aliases before the captured Store read. The live read path uses source-bound effects, and downstream read handoff refuses while a close slot owns a payload. Weak worksheet authority is checked and dismantled before the address leaves the retained owner.

All three staged Rust modules parsed and the three isolated domain ownership tests passed again. The new framework close driver has only syntax and source-level API verification. Its full trait bounds, native resource receipts, close-path cancellation transitions and zero-outstanding mounted Store state remain unverified. No watched production source changed.

## Production preview handoff

The worksheet authority, vacancy bounds, and array preview now use the same live transfer implementation verified by the isolated harness. The preview checks the exact snapshot owner, rectangle bounds, and availability of the original formula before taking either input. Wrong-snapshot and invalid-rectangle refusal preserve the formula allocation and worksheet authority. Bounds refusal returns a static diagnostic. The worksheet cursor can release its weak binding after scratch retirement while the matching strong Store owner is still live.

Three isolated Rust laws passed against the live handoff plus the staged owner transitions. The existing managed array-creation test now includes an equal-content foreign snapshot and an invalid rectangle before the successful preview, with the original formula allocation checked after each refusal. A full workspace run of that law is still pending. Repository limits checked the changed owners with zero overages. The mutation test closure is at 3,986 of 4,000 active lines and inferences at 3,924 of 4,000.

The mounted operation still needs to call the handoff from its source-bound retained worker, finish phased mutation and cache construction, and publish through Store. The one-unit array vacancy work was independently reproduced and remains staged while deeper traversal accounting is verified.

## Live vacancy progress and retirement

The production array vacancy and group wrappers now carry a paid dispatch across turns when only one semantic unit is available. The next grant can reach the real child scanner. Zero grants retain the cursor, and larger grants keep the existing completion and refusal outcomes. The first managed insertion-placement law now exercises one-unit grants in both SpreadsheetML namespaces.

The live vacancy can begin terminal retirement independently of ordinary storage release after a completed scan. Retirement blocks new scanning and reservations, transfers the original pending diagnostic, and requires complete allocation grants before releasing each overlap buffer. The array preview refuses advancement and forward diff construction once retired and returns its original snapshot and creation owners after internal buffers drain. The existing managed array law now checks returned snapshot pointer and creation equality.

The isolated retirement law passed against the live storage implementation, and three original transfer and close tests passed. The real worksheet, array group, formula child, merge and overlap scanner harness passed on the live wrappers in both namespaces at grants 1, 2, 7 and 64. The harness uses lightweight XML and framework stand-ins; the mounted Store worker remains incomplete. The overlap tree and heap still have input-dependent operations inside a semantic unit, and errors still lack an exact current-turn work receipt. Repository limits checked with zero overages and the inferences crate at 3,978 of 4,000 active lines. Larger changes need a crate boundary that frees that closure.
