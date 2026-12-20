# Native Receiving Retained Output

The media archive loader must inspect the original callback output even when a later Source settlement refuses. Restored the exact peer-authored generic `retained_output(&self) -> Option<&T>` on `OriginalNativeReceivingOutcome`; it borrows the successful value or `NativeCallFailure.output` and does not change independent refusals. g1-m02 and g1-m10 supplied the same source hash.

Added a four-case language-neutral fixture and a Rust regression checking successful and refused outcomes, missing output and pointer identity of the borrow. An independent SQLite decision oracle passed all four cases. The Rust test and Cargo build were not run to preserve the active component build.
