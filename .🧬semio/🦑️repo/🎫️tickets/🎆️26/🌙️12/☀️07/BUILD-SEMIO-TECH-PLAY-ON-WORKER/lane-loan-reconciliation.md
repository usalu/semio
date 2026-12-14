# Lane Loan Reconciliation

Read-only comparison: published Rust `54776ab1449a457813c2323dfd6f40dc5cc8093b630e02b16ba5179a3b434c53` declares `81df1e0739464790228f2686618950560576a46d2fb52d0a67eaa1e260804cfd` as its base. The base already contains the new effective light-lane ceiling, and additionally has the borrower-as-held rule and `lend_lane`; the published rewrite drops those two lane-loan behaviors. The live Rust evaluator also needs the call to that helper.

Published TypeScript server blob `2b3d3097367fe6b337c7bdd45a69daf9f9907f2ce446c6441975b7540015cbb8` contains `lendHostLaneV1`, the borrower-as-held rule and the same effective lane ceiling as live `c6e4fcfc`. Restore these semantically while retaining the live `cargo-growth` small-request exclusion and other current evaluator changes. A borrower occupies the light lane; otherwise the oldest eligible memory-blocked heavy head borrows only when alone or sufficiently aged, and only if admitted by the unchanged full-host evaluation; preserve earlier admissions and keep competing new admissions queued.

Live schema Rule already lists `lane-loan`. Validate both language implementations against the independent Python lane-loan oracle and the grant/trace rule-enum test; verify the cargo-growth exclusion and memory ceiling remain intact. No source, active service, or build was changed during this audit.

## Reconciliation

The live TypeScript evaluator had already regained its lane-loan helper; its explicit cargo-growth exclusion was restored. The Rust evaluator already called `lend_lane` and retained newer peak shedding, while the light-lane module lacked the helper. Restored the published base implementation additively, including borrower occupancy, retaining the current effective lane ceiling. Updated the light-lane fixture case where the previously forbidden idle heavy borrower is now admitted.

Managed Bun lane-loan, rule-enum and light-lane tests passed in `20261212T235325797Z-66425-473knw` (6 tests, 94 assertions). A Rust test was not started: the live capacity queue still shows Play waiting for memory and the requested test would compete for its grant. No services or processes were signalled.
