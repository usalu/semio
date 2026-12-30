# Pure conflict-state classifier

[conflict-classifier.py](conflict-classifier.py) exposes `classify(row)` and `classify_rows(path_to_row)`. Every row must contain exactly `working`, `staged`, `heldQueue` and `observedSnapshot`, each either `null` or one of the closed put, link and delete states in [conflict-classifier.schema.json](conflict-classifier.schema.json). A put matches only when digest, byte length and executable flag all match; links match only on exact target; deletes match deletes. A null is kept as its own kind, not converted into a delete.

Each result contains the four `kinds` and all six pairwise `comparisons`: `same` for identical non-null normalized states, `different` for differing states, and `both-null` for two nulls. The latter reports the two input values only; it does not prove that two underlying sources share a file or that a historical absence is current. Every result says `snapshotObservation:"historical-unverified"` and `defer:true`; it chooses no winner and grants no application, publication or deletion authority. An enclosing verifier may separately establish trust, but this helper cannot turn a boolean into that proof.

`classify_rows` preserves every supplied nonempty path exactly, including order and spelling, and refuses the entire mapping with an error naming the offending path on an invalid row. The caller must detect duplicate paths before constructing a mapping. Missing source data or unverified digest, byte count, executable flag or link target must not be manufactured into `null`: an incomplete state must remain unresolved outside this classifier. Hashes and snapshot content are compared as supplied; this helper does not read or authenticate them.

[conflict-classifier-cases.json](conflict-classifier-cases.json) supplies 15 language-neutral cases. [conflict-classifier-test.py](conflict-classifier-test.py) passed them and checked 906 synthetic paths without omission in run `20261227T095532209Z-94818-ps5wse`. [conflict-classifier-check.cjs](conflict-classifier-check.cjs) independently checked all cases using AJV and field-by-field Node semantics in run `20261227T095507865Z-93812-599fmj`. No live state or snapshot was read by these checks.

```text
repo tools exec --light python -- '<ticket>/conflict-classifier-test.py'
repo tools exec --light node -- '<ticket>/conflict-classifier-check.cjs'
```

Replace `<ticket>` with this report's containing directory. The caller owns source normalization, byte evidence, any trusted-cut proof and all subsequent decisions.
