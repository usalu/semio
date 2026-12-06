# Physical checkout capture for registered builds

The 623-input release captured its full checkout in 90 s, observing 174,553 leaves at seal and publishing 174,237 regular files, 1,717 MiB. This measurement is for the registered build's checkout owner. It is separate from the task snapshot owner whose 1,015-file capture uses the Rust batch-copy actor.

The registered checkout now creates its staging root exclusively. Concurrent leaves share one pending directory creation per parent. It first creates each destination file exclusively and removes an old destination only when refreshing a leaf already staged during a retry. The directory map is invalidated when an obsolete branch is removed. Empty directories are still reproduced.

A neutral fixture injected a file into a fresh staging directory before that leaf was captured. The old owner silently replaced it and published. The new owner refused the capture. Thirty-eight tests passed with 304 assertions. These include topology transitions, scoped holder lifetimes, cancellation, permissions, a real build against pinned bytes, independent Python digests and SQLite holder checks. The TypeScript check passed. The holder fixture initially exceeded the declared 160-character staging-root bound under this ticket; shorter temporary names retained the same test and passed within the bound.

A forwarding filesystem trace counted real staging calls on 96 files. Directory creation calls fell from 102 to 6 and removals from 97 to 1. Both copies produced the same digest and exactly 96 file-copy calls. Four alternating pairs captured the same 1,025-file, 9.35 MB physical subtree and verified every resulting checkout. Median capture fell from 254.63 to 203.33 ms. Earlier separately queued triples were noisier and favoured the previous implementation. These samples do not predict the full 174,237-file build time. The change postdates the 623-input release.

The scripts are trace-checkout-stage-calls.ts and compare-registered-checkout-capture.ts. Their JSON receipts, five-file test log, TypeScript output, and four source digests are retained under the ticket generated routes directory.
