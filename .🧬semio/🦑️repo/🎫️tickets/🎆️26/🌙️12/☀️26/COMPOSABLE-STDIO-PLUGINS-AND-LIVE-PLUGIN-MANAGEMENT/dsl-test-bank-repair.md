# DSL test bank repair

The receive test and two archived owned-receiving tests mounted nonexistent paths to the same funding API. The complete existing `bank.rs` implementation was moved unchanged into `🧬️schema/🫴️receiving/📥️owned/🎟️work/🧪️tests/📥️bank/🦀️.rs`, and all three paths now resolve to that one source. The moved contents and all three resolved paths were checked.

`repo limits` on the DSL passed with no over-limit findings; two pre-existing near-limit notices concern the record test compile unit. A focused `repo test-file --dry-run` waited for host capacity and was cancelled; no Rust test ran.
