# Replication original error export

The retained Hub Cargo failure named two imports of `semio_framework_replication_frames::OriginalErrorCode` in the replication facade. The current and held wire crate instead define the canonical closed type as `original::ErrorCode`; its five values are `InvalidRequest`, `StaleFrontier`, `Unavailable`, `Corrupt` and `Canceled`. Both invalid root re-exports were removed. The active Hub document-socket wire owner already imports `protocol::original::{Client, ErrorCode, Server}` and its error mapping uses this type. A separate older original-source file is not mounted by the active socket owner and was left untouched.

A gated parse-only `rustfmt` check could not start because `rustfmt` was absent from the command PATH. No Cargo build was run by this correction. The active retained cut is immutable, so the repair requires a fresh capture before it can affect a build; Rust compilation and the full Hub remain unverified.
