# Owned EPW writer position

EpwWriterPosition stores emission position and two formatted integer strings without borrowing the EPW snapshot. It checks the source address at every call and exposes a stable token with an explicit commit so PagedUtf8AppendCursor can retry that token without advancing the producer. EpwWriter remains a borrowed wrapper for the existing synchronous API. Record fields are obtained by field_at, avoiding 35-field array reconstruction and repeated string allocation.

The caller must hold the original immutable and stable at that address for the whole cursor lifetime; the address check does not prove immutability or defend against address reuse after the source has been released. The task must retain the admitted original and must close each paged append before committing its token. Allocating the two header strings, funding pages, cancellation and controlled retirement, pairing with a link, publication, and persistence remain integration work. The token commit is caller-authorized and does not itself prove append completion.

A Rust law was added first for token stability, source mismatch, fixture output and completion, but native tests were not run during the no-heavy-build restriction, so there is no Rust red/green or compile verdict. Existing refusal/budget test continues to exercise the wrapper when run. Independent D3 CSV and TextDecoder fixture oracle passed repo run 20261228T031522817Z-80792-6aidyu (1 test, 4 assertions); it validates fixture expectations and does not execute Rust.

Changed stdio EPW natural/⏳️writer.rs and natural/🦀️.rs, io/🧪️tests/🔬️unit/🦀️.rs, and added io/🧪️tests/🔬️unit/🟦️writer.test.ts.

## Fixed capture staging

EpwCaptureBuffer groups writer fragments into a fixed 4096-byte UTF-8 staging area before a paged append. Each fill advances at most one token fragment, does not allocate and refuses to write when fewer than four bytes remain. The caller must keep the stage stable and clear it only after the appender has closed. A native law covers repeated records across multiple stages, but has not been compiled or run. This is a preparatory seam, not a capture owner: no funded append driver, 8 MiB cumulative owner, cancellation/retirement composition or retained output publication is implemented. Appending individual lexical tokens directly would retain hundreds of thousands of small pages. No new runtime tests were run.
