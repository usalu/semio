# Native Retirement Loan Owner

The fresh managed gateway compiler found `NativeRetirementDecodeControl` referenced from the decoding crate, although the type is now owned by `semio-framework-value-native-decoding-loan`. A repository-wide exact search found five stale references: the store's lifted publication, composition publication, and three paged-store mutation test helpers.

All five now name the actual loan crate. The store and paged-store manifests already depended on it; composition publication now declares its direct local path dependency. The next managed compile must use the existing exclusive path-only Cargo lock owner before the final locked child; no lock was edited manually.

The `retirement-owner.json` fixture and Bun/SQLite source-contract regression failed on the old namespace and then passed (one test, twelve assertions). This checks all affected paths and the direct manifest declaration; it does not replace compiler-backed verification. No compiler build was started by this investigation.
