# Archive load state wire ownership

The live Rust app-channel closure measured 4,006 active lines with explicit test and testkit cfg. The production selection measured 3,991. The guarded limit is 4,000. Reproduction `20261229T142021880Z-27657-4ge1kk` measured the overflow through the existing source scanner, then independently compared the browser channel's archived load-state bytes with Protobuf writer output. The lib manifest has `test = false`. The larger count measures the explicit source selection.

The archive-status owner now defines the state tags, and the channel codec invokes that owner in encode and decode. The same known tags and unknown-state fault are preserved. The shared neutral fixture includes the five valid tags and three invalid bytes. The browser codec and independent Protobuf assertions passed alongside the source-boundary test, two tests and 16 assertions (`20261229T142051240Z-28709-jbzbo8`). The native Rust test reads that same fixture and has not run. The source scanner measured 3,977 active production lines and 3,992 with test and testkit cfg. The archive owner measured 701 and 1,125 respectively (`20261229T142120429Z-29773-8zl8af`). No limit was changed.

The active native run uses immutable source `960fb2831d0b`, captured before this archive-status refactor. The earlier channel preamble correction is present in that cut.
