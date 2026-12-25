# Fixes made in `ccx` during round 5 that ccy and live need too

1. `.cargo/config.toml`: `-Z threads=0` -> `-Z threads=1` (4 `rustflags` lines). Proof (`threads-proof-1224.sh`, 25.12., without incremental compilation): threads=0 two of 41 rlib/rmeta files differ between two builds, threads=1 none. With incremental compilation on, about half differ under either setting.
2. `📡️replication/📦️packages/🦀️rust/🦀️.rs`: re-exports `MEMBER_PARTS_MAXIMUM` and `HISTORY_MINIMUM_FRAME_BYTES` (copied from live; ccy needs it). `🌎️hub/Cargo.lock` was rewritten by cargo (4 stale edges removed).
3. `📡️replication/⚙️codec/{🦀️.rs,🎟️history-limits/🦀️.rs}` copied from live (history read policy; ccy needs it).
4. `💡️inferences/🕸️model-graph/📡️session/🦀️.rs` `RunTrace::start`: no struct update on a `Drop` type (E0509).
