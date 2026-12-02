# XLSX Sparse XML Child Origins

The neutral cases cover empty and fully removed trees, interleaved removals and additions, a same-row follower replacement addressed by its original coordinate, sparse indices near one trillion, invalid duplicates and ordering, and out-of-range indices.

`xlsx-sparse-origin-oracle.mjs` independently models modifications against original positions by applying descending removals and ascending final-position insertions to JavaScript arrays. It emits 4,069 records covering all base lengths through six, every removal subset, up to three additions at every valid final-position combination, and the neutral sparse and invalid samples.

The standalone `xlsx-sparse-origins.rs` candidate validates sorted unique sparse indices and uses binary rank/select searches to map final positions to original indices or added ordinals and original survivors back to final positions. It does not scan or allocate in proportion to base length. Its isolated rustc test passed every oracle record, with work proportional to logarithms of base length and sparse edit counts. Run the oracle before compiling the candidate, since its generated TSV is included by the test.

The JavaScript array oracle exhaustively covers small cases; trillion-position samples are explicit expectations rather than dense array materialization. The candidate is ticket research code, not an integration test or a production implementation, and validation/index preparation is synchronous.

## Sparse-only rank lookup

The candidate now compares each edited index minus its edit ordinal against the surviving child's rank. Those adjusted indices are monotonic, so each search depends only on the count of sparse edits. Both directions use O(log removals + log additions) work, independent of worksheet length, and allocate nothing after validation. The independent JavaScript oracle regenerated 4,069 records. Both isolated Rust tests passed, including a new `usize::MAX` length case. The first compilation required regenerating the oracle TSV after an earlier cleanup.

This is ticket research code. The current XML diff composer still materializes dense origins, and the XLSX revision view requires constant-work child access. Using rank lookup in a retained view will need charged comparisons or a separately funded index. No production source changed during this refinement.
