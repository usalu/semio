# Norm Mounted File Audit

Literal Rust include scan under ✏️s/🔌️plugins/📕️norm, excluding target and node_modules; checked filesystem presence. Dynamic expressions and macro-generated references are outside the scan.

Confirmed missing literal include_str! test fixtures (relative to 🗿️artifacts):

- 🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/: json-arm-issuer.json, json-ready-transition.json, zones-none-cases.json, json-release-cancel.json.
- 🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/evaluation-custody.json.

These are compile blockers when the containing test modules are compiled; reachability in the active release graph was not established.

Naive path matches in EN1992 and EN1994 surfaces and the live-editor companion require Rust module/macro context to resolve; not classified as missing without that context. No source was modified.

All five fixtures were subsequently restored byte-for-byte by the release owner, matching two retained snapshots (managed run 20261220T031203299Z-21874-stpvnw).

## QuantityKind match audit

Source-pattern scan of Norm Rust QuantityKind and aliases found no additional concrete non-exhaustive match of the shared compliance enum. The corrected app formatter uses it; viewport and structural colour-map use the structural scene enum, and VdiQuantityKind conversions/serialization match the distinct VDI enum. Compliance units match UnitFamily and return QuantityKind. This scan is not a compiler proof. No source was changed.
