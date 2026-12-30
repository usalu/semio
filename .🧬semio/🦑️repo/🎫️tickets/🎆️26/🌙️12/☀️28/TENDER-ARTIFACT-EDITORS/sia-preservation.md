# Preserving SIA sources

The preservation route takes the original E1S or CRBX bytes and the edited tender. It compares project metadata, ordered position identity, structure and descriptions with the original import. For an eligible UTF-8 IfA18 source it writes quantity and price changes into existing fixed-width G6 records. Individual edits require a unique planned quantity record without an unsupported breakdown or status. Whole project changes, unsupported totals or conditions, ambiguous records and unrepresentable numbers are refused. An unchanged eligible input returns the same bytes.

CRBX export preserves attachment names and content, the primary E1S name, references to recognized annex records and the raw ZIP comment when it is independent of Semio data. It rebuilds the container and ZIP CRC values. Compression and ZIP-entry timestamps and attributes may change. A valid Semio companion is regenerated with the changes. Stale or conflicting companions are refused to avoid discarding unrelated native data. The resulting archive or E1S file is reopened and compared against the complete edited tender before export succeeds.

This route edits existing simple amount records. It does not create missing measures in unpriced catalogues, rewrite contract totals or edit legacy IfA92 files. Original archives with unsupported financial conditions require a workflow that understands those records. The package check exercises interoperability and does not establish CRB certification.

## Verification

Five automated tests cover exact E1S changes, CRBX attachment retention, comment and sidecar replacement, rejection of stale or corrupt data, and refusal of ambiguous or unsupported edits. Python's ZIP implementation independently created a deflated fixture with an attachment and binary ZIP comment, then verified the output CRC, exact preserved attachment content and unchanged E1S bytes outside the intended numeric fields. The shared neutral SIA fixture provides the project and positions. Strict TypeScript checking passed.
