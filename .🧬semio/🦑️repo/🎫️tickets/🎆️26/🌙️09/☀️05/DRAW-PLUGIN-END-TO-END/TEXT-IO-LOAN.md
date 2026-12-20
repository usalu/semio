# Store Text IO Decoding Loan

The held Draw build failed because the text IO crate could not resolve the native decoding loan crate. The current live text IO manifest already declares the exact first-party loan owner, and the root Cargo.lock already lists that dependency for `semio-os-store-text-io`. Both are consistent with the live Rust reference; the held source cut predates that state. No code or lock changes were made, and no duplicate build was started.
