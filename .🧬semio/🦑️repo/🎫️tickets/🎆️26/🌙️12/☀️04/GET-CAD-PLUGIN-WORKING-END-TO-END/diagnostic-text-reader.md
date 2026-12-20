# Diagnostic Text Reader

The new unmounted `⚠️diagnostic/📝️text/🦀️.rs` holds an inline `TextReadCursor`, source identity and UTF-8 carry only. Its bounded quote allows zero-work refusal. Its proposed `append` reports `DiagnosticTextStep { copied, work, finished }`, distinguishing a paid chunk traversal with zero copied bytes from an actual byte copy. It checks source identity and the caller's already admitted output capacity. It retains no heap allocation or borrowed source and therefore has no separate paid retirement.

The existing unmounted `parts` contract must be changed before mounting: account only actual copied bytes when `TextReadCursor` yields a shorter window or `Pending`, while charging the inline state update and actual work. The root must mount the reader and its Rust tests with the existing paged-text and test dependencies. This work has not been typechecked or executed under Rust, and it does not unblock CAD by itself.

The neutral fixture includes empty, ASCII and split Unicode cases. A SQLite UTF-8 byte oracle and fixture schema passed 1 test / 7 assertions (`20261220T103038932Z-69344-pqmui3`); this validates the fixture, not the unmounted Rust implementation. The authored Rust tests cover byte progress, zero-work refusal and changed source identity, and still need to run once mounted. Chunked `Pending` and cancellation tests remain necessary at integration.
