# Instance host test source boundary

The repository Rust closure reader measured the host app library at 262,022 bytes and its test target at 276,707 before the move. The four test-only source files accounted for 14,685 bytes; moving any proper subset alone could not remove the 14,563-byte overage. Embedded fixtures were counted separately.

The portable archive member byte-reference receipt implementation, its complete nested tests, and their two existing JSON fixtures now live together under `semio-plugin-instance-members`. The mounted app already depends on that crate and imports the same receipt functions. The implementation and fixtures retain their logic and data; the test uses the framework's existing serde_json re-export. No dependencies or source limits changed.

After the move the host app test closure measures 256,268 / 262,144 bytes, the host app library and Wasm app library 249,207 / 262,144, and the receiving members host test 105,379 / 262,144. The light boundary regression uses the repository closure reader and an independent SQLite predicate and passed all four assertions. Tree-sitter parsed the moved test; it reports two existing grammar limitations on `impl Trait + ?Sized` in the moved production source. No native compiler test was started during release reconciliation; the moved Rust test target still needs its admitted native run.
