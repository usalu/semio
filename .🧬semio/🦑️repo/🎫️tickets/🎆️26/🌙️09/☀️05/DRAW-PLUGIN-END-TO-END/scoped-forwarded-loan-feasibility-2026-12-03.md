# Scoped Forwarded Loan Feasibility

A standalone Rust model in `🗑️generated/scoped-forwarded-loan.rs` compiled with installed nightly `1.99.0-nightly (9f36de775 2026-07-19)` and passed success, operation refusal after partial work, actual suspension, nested-loan refusal, and original authority restoration. Final counters were 9 bytes allocated, 9 units performed, and 11 fuel remaining. The borrowed port was the same original port throughout.

The signature `run: impl AsyncFnOnce(&mut Authority<'_>) -> R` compiled; `for<'s> AsyncFnOnce(&'s mut Authority<'s>) -> R` failed E0597 because it ties the borrow of the local child to its internal receipt lifetime. A borrowed object-safe forwarded-hop variant enables a short-lived child authority without moving the original receipt. Reject a nested lender rather than silently replacing it.

The model does not exercise the real observer, forwarded ledger and refusal precedence, or StepContext fuel posting. An async scope that is dropped during suspension needs a settlement guard, unless its driver proves the operation cannot suspend. This experiment does not identify the Draw first-fault path.
