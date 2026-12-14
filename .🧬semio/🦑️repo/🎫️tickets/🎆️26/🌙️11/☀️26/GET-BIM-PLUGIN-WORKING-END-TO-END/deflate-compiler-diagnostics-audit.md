# Deflate Compiler Diagnostics Audit

The pinned native output `.cache/f/runs/20261213T175616564Z-34988-ipfhfm/output.log` reports eight errors in the Deflate package. The misplaced derive immediately above the sealed source module belongs on `OwnedDeflateEvidence`; it has only two lengths and a CRC, so Copy and PartialEq apply to evidence rather than the retained encoder or source. This resolves the derive, equality, and borrowed evidence errors.

Call `size_of::<Option<S>>()` in both source admission and return. The missing calls produce three type errors. Convert returned paged source work from u128 to u64 with checked conversion in the Deflate cursor and ZIP directory path, and reject work greater than the original u64 quote. Both child calls have already run when their reported work is observed; overflow or overquote is an invariant failure, not a fresh attempt.

The count-to-emission transition in `begin_emit` checks the grant but does not call `effect.performed` before restarting retained state and updating scalar fields. Its enclosing accounting must prove the transition was paid or the transition must perform the work before mutation. The source handle remains exclusively owned and must return only after encoder pages have retired.

Read-only inspection only; no Cargo or live source changes.
