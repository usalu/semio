# Retained workbook epoch and ISO literal

The new workbook-selection epoch cursor scans the actual discovered workbook root in bounded grants, validates Transitional or Strict namespaces, defaults missing properties or flag to the 1900 system, resolves valid boolean flags, and refuses duplicate properties, duplicate flags, malformed flags and changed source root. The language-neutral fixture and JSON Schema are in workbook-selection/🧪️tests. The existing workbook discovery exposes its selected part root without another path scan.

WorkbookSource now owns that cursor and advances it within its existing authenticated original-source effect. Each step validates the original proof and quotes its fixed retained state, waits on insufficient grant or cancellation, and publishes the epoch only after the scan completes. The epoch is readable only while that same source and original read remain current. A mounted original-workbook roster law now exercises insufficient-grant waiting, the default 1900 epoch and continued original lease; the mounted law is not yet Cargo-run.

LiteralCellCursor can accept an optional epoch in its existing one-unit XML traversal. It parses supported ISO values to epoch-aware numeric scalars, including fragmented Text/CData; it refuses missing epoch, malformed input, unsupported timezone offsets and formula references. Existing live callers still use the no-epoch method and therefore conservatively refuse ISO values.

Independent and source-level checks:

- Actual workbook epoch cursor and actual qualified-name/namespace cursors matched lxml on 18 fixture and namespace cases at grants 1, 2 and 7; openpyxl preserved the two date systems in real workbooks: run 20261227T145843431Z-94454-o8bju3.
- Actual LiteralCellCursor, qualified-name, namespace, revision-view and ISO codec sources passed the 1900/1904, Text/CData, absent-epoch, invalid, offset and formula-refusal probe: run 20261227T145843423Z-94453-id913h.
- Actual WorkbookSource epoch method bodies type-checked and exercised low-grant waiting and completion with mocked Store/effect surroundings: run 20261227T145843452Z-94455-2rsmb4. This does not prove a mounted Store receipt.
- Python jsonschema validated the neutral fixture against its schema: run 20261227T145644324Z-79889-18i722.
- Added real Rust unit and mounted laws; Cargo was not run and no additional heavy request was submitted.

The live reference command cannot directly consume WorkbookSource: the workbook-source crate already depends on the commands crate that owns ReferenceLiteralCursor, so the reverse dependency would form a cycle. The remaining real handoff requires moving the authenticated workbook source/epoch authority below both crates or relocating the reference owner above them, then making the receipt mandatory for the epoch-aware path and updating direct, range and insertion orchestration. Passing a caller-supplied boolean would permit a stale or forged epoch and has deliberately not been wired. No mounted numeric recalculation or complete end-to-end ISO feature is claimed.
