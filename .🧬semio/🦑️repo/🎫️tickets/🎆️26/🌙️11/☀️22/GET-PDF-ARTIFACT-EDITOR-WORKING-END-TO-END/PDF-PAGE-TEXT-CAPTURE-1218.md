# PDF page text capture and operand positions

27 December 2026, 12:18 UTC.

The page text command reads the source text once. That value is passed to the revision guard, no-op check, and editable-run rewrite within one action. A stale revision is rejected before the no-op check. The rewrite still checks the fragment layout and font admission and can refuse a current edit it cannot safely represent.

The operand locator advances one scalar cursor and one end-of-line flag over the ordered operators. It records each operand's text range without building a second page-length character vector. Node and independent Python controls compare the prior and revised text/operand positions on an empty page, mixed Unicode, and explicit line transitions. The mounted command and locator sources parsed using pinned Rust. Exact excerpts and regression definitions type-checked without code generation. The independent prior/revision witness is in [the page text audit](PAGE-TEXT-PRIOR-REUSE-AUDIT-1213.md).

The release fixture suite passed 390 Node checks with the pinned Python oracle. Six Bun authorizer draft checks passed separately. The offline inventory oracle now hashes in fixed 1 MiB chunks and the exact installed proof inventory passed. Three historical root-worker plan tests refuse the same changed Vite preimage and were kept outside this run pending a separate owner audit.

Native PDF execution and current-source browser Save/reopen remain pending. The published proof of concept predates these changes.
