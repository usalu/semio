# Exact peer folder archive receipts

The worker accepted peer mutation IDs while still holding older bytes, letting settlement report ready. This was reproduced in 20261228T181656987Z-18171-5od7bl. The writer now qualifies saved IDs with the digest of the successfully written archive. A follower keeps its edits pending until the renderer positively applies the same current archive. Willingness to close follows the same pending ledger. A different digest or an unavailable application does not clear local edits.

Managed Bun 20261228T182138044Z-31928-fuhclh passed 44 tests and 142 assertions. Cases include both delivery orders, exact/foreign hashes, unavailable application, stale reads and late handoff. Node's digest, Ajv and SQLite provide independent checks. The receipt cache retains evidence for eight revisions, so dropped or unavailable evidence fails closed. This is live-source worker regression coverage; the newly packed two-tab replacement race still needs Chromium verification.
