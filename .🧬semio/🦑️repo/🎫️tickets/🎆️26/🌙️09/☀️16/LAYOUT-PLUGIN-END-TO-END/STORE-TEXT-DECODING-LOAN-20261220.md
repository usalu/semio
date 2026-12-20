# Store Text Decoding Loan Dependency

The current descriptor build failed E0433 because `semio-os-store-text-io` references `NativeRetirementDecodeControl` from the decoding-loan crate without declaring it. Added the exact existing local crate dependency and the corresponding Cargo.lock package edge. The referenced loan package and lock package were already authored; its mounted Rust lib exposes the expected two-lifetime public type.

The independent Bun TOML parser oracle `STORE-TEXT-LOAN-ORACLE.mjs` passed: the path resolves to the exact uniquely named crate and the consumer lock entry names that dependency exactly once. No Cargo compilation was run, so a successful rebuild remains to be established.
