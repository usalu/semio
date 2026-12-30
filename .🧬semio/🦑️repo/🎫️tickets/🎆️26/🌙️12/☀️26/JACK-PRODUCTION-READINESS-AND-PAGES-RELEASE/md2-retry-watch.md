# md2 retry watchdog

The original md2 parent `20261229T190741707Z-31742-q7oqfl` was abandoned with `owner-gone`, while its exact nested Cargo run `20261229T191314212Z-45663-l1ds0s` was still running. All 15 md2 stage postimages matched its held pool-1 overlay in `20261229T191835697Z-60480-2n26pd`.

The ticket-only watchdog checks the abandoned parent and exact child Original, stage manifest and tree inventory, and both live Cargo lock digests. It permits a single recorded retry only after the actual earlier child finishes successfully; failure, cancellation, or unproved abandonment stops it. A physical lease and exclusive persistent reservation guard against duplicate retries. Neutral Ajv and SQLite checks passed in `20261229T191936073Z-63192-qyl6lo` after expected red `20261229T191852246Z-61151-7bo6ah`.

The watchdog run `20261229T191944250Z-63396-5wridl` stopped without starting a retry: the exact Cargo child had completed with exit 101. Its editor tests reported 87 passed and one failed, `component::tests::pick_targets_reports_line_and_token`, at `✍️editor/🧪️tests/🔬️unit/🦀️.rs:685` because the output lacked a token domain. Its terminal record and log were inspected in `20261229T191951910Z-63619-300rda`. No retry owner reservation was written. Resolve and verify the actual failure before attempting another native run.
