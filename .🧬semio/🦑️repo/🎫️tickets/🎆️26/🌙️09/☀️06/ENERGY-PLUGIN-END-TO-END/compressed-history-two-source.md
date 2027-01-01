# Compressed History source domains

The retained dictionary binds ranges to the original SPR source identity. The semantic edit decoder currently receives the same source argument for payload and dictionary lookup, so substituting inflated payload bytes would fail dictionary identity checks or require an unsafe identity substitution. These domains must remain separate.

The private HistorySemanticSources prerequisite accepts an original byte source and a paid Deflate payload only when the original identity, exact verified frame range, declared decoded length and verified-complete payload marker agree. It returns the original dictionary source and decoded semantic source separately and rechecks provenance before borrowing. A payload taken through the partial/cancellation path is never marked verified complete, even if its length happens to match.

The native paid Deflate law now exercises both domains and rejects different authority, range, size and partial payload; these native tests are not run. The language-neutral provenance fixture was checked independently by SQLite in run 20261231T201707612Z-34720-gy3v3u. Rust grammar passed run 20261231T201800409Z-41111-z8it9j and History source admission passed run 20261231T201800407Z-41110-4pc8q3. Native capacity status reported danger, negative headroom and 19 waiting requests, so no additional Cargo job was started.

This is not a semantic decoder integration. The retained History reader still rejects compressed semantic frames, and full source-aware child interfaces, dictionary lifetime, cancellation and ordered retirement remain open.
