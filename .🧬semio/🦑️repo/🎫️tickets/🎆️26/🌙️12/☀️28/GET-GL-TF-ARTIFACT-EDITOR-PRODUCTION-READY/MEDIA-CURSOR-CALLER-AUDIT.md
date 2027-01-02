# Media cursor borrowed caller audit

The live cursor, buffer, recipient and intrinsic media borrow the source loan through the same declared lifetime; the buffer copies those references from the cursor and donation passes them to the recipient, while emitted intrinsic media retains the loan. The owned page checkpoint instead accepts and validates a loan each turn. No double lifetime applications remain in the plugin source search. The 0ca snapshot was no longer present for an independent old-to-live file diff; the frozen compiler diagnostic establishes the prior malformed recipient implementation.

A repository-wide symbol search found direct external use in `🔌️plugin/🎞️media/⚠️turn/🧪️tests/🦀️.rs`, where the cursor is created and consumed within the original-source closure; other direct usages are in the cursor module tests. No production caller using these types directly appeared in the search, although reexports remain public.

Two test-only drop-check risks merit compiler verification. In `original-media-cursor/🦀️.rs:456–458` the `early` option can hold a recipient with a destructor borrowing the source and remains in the outer scope when source is moved at line 516. In the intrinsic test, `replay` at line 581 can hold a destructor-bearing intrinsic output while the loan is moved at line 593. Explicitly dropping each empty option after the refusal assertion would make the intended retirement order clear if the compiler reports the expected borrow error. These are static suspicions, not observed compiler diagnostics. This audit did not edit product source or run a build.

## Attempted standalone check

`media-drop-check.rs` contains a minimal destructor-bearing borrowed option and subsequent owner move. Both documented managed invocations (`rustup run nightly-2026-07-20 rustc` and direct `rustc` through `repo tools exec --light`) were classified as 3,584 MB Cargo jobs and queued; both of these own queued attempts were cancelled. No Rust compiler result was obtained and the proposed test-only edits were not made. A real controlled compile is still required to confirm or refute the drop-check concerns.
