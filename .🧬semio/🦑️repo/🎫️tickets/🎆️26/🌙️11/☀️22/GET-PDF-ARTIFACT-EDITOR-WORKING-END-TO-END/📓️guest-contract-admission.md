# Guest contract test source admission

The `a047cf3da287` OS native test source admission refused `semio-plugin-guest-contract` at 33/32 files and 259,184/262,144 bytes. The private `fault_batch_tests` module in `reactor/context/call/failure/tests/fault-batch.rs` was moved unchanged into its existing parent `failure/🦀️.rs`; the original module name, scope, test and assertions remain. Its relative `include_str!` path was adjusted to address the identical lifecycle retry fixture. The separate test source was removed.

This removes one admitted source while adding only the inline wrapper and adjusted fixture path, within the historical 2,960-byte margin if other sources are unchanged. Static checks confirm the fixture resolves, the named test exists once, and the removed source is absent; `repo limits` reports no violations. The fresh actual native test admission and compilation remain required; no heavy test was launched here and concurrent source changes can alter the census.
