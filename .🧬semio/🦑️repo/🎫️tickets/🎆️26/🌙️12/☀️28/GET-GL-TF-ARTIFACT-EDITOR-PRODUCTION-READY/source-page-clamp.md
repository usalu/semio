# Large Source page selection

PagedDraft rendered a clamped page when editing removed the last page, but retained the old selected index. When the draft later grew to the old page count, the editor jumped to that old page even if the user was editing the remaining page. The mounted regression reproduces this by deleting the only character on page two and inserting at the start of page one; before the fix the page selector jumped to two.

The component now commits its clamped selection in a layout effect, before the next user interaction. The complete draft and UTF-16 page boundaries are unchanged, and the mounted regression checks the entire text, visible page and focused input. Existing page tests independently reconstruct Unicode with TextEncoder/TextDecoder.

Validation: ticket source-focus.vitest.ts via repo tools exec --light vitest: 69 passed across three source editor test files. The focused run before the fix had three passing tests and the new mounted test failing. No WASM rebuild or release browser was run.
