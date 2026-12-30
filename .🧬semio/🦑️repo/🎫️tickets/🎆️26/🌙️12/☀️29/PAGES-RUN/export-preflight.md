# Programming export preflight

Programming opts into the `repository-256` path authority when exporting its verified cohort. After the held physical roster/content validation and the exporter’s cohort and manifest validation, the exporter checks absolute UTF-16 lengths for both the final candidate and its `.partial` sibling before touching staging. It covers each manifest member, generated family manifests, the cohort descriptor and CDN descriptor, and reports the offending path and length. Other Play export callers do not opt in.

The shared JSON fixture and Bun regression exercise exact 256 and 257 UTF-16 boundaries with an astral character, invalid manifest ordering, a generated family manifest that exceeds the limit while its payload fits, and preservation of an existing staging directory after refusal. The existing test fixture was corrected to resolve its ticket output inside the test checkout.

The focused `repo test-file` run passed 3 tests and 52 assertions before the last two fault cases were added. The final direct `repo tools exec --light bun -- test` run passed 3 tests and 56 assertions. No full build or browser was run.
