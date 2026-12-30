# Pooled native compiler diagnostics

The native XLSX suite batch `20261229T145522980Z-27234-pdopo3` preserved the retained-command failure summary but dropped both E0433 diagnostics when warnings displaced them from the local child runner's rolling output. Blocker `g1-m11-1018` records the failure.

The pool child now keeps bounded early compiler error lines from stderr beside the rolling output and appends any missing lines to the failure result. Separate incremental decoders preserve UTF-8 across chunk boundaries. The aggregate output remains within the existing limit, with the diagnostic budget drawn from the existing error character policy.

A real child writes the split error prefix, two errors, then enough warning output to rotate the tail. The SQLite oracle independently identifies the two expected diagnostics. The regression reproduced on the old runner in run `20261229T153414727Z-48468-kt0obl`. The updated runner passed all 18 selected local pool tests in run `20261229T153450047Z-75157-vqsyuz`. The installed-repo integration case was filtered for this check.

- Child runner SHA-256 `6e923e61b4a7e427eddecd8644ccfd7d666eba121f57e565c054192b80b0d763`
- Pool test SHA-256 `3285d74f29ec1a0baca848a8d26892c75b396663fe07aa1bcfec67840dd93e5b`

Previously buffered runs use the old runner and cannot recover discarded output. The pinned release source predates this repo tooling change. The crate-level compiler diagnostics are still outstanding.
