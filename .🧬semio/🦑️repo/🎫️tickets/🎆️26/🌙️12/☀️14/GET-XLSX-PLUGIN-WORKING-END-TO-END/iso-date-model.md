# ISO date model integration

The projected cell union now carries `IsoDate(String)`. Ordinary `t="d"` values and formula caches enter the same typed reader and retain their authored text, including invalid or unsupported offsets. Workbook construction and cell rebuild emit the same XML cell type and value; the text and binary diff encoders carry their own date tags. Native range clipboard packets carry an explicit `isoDate` member. The editable spelling preserves the lexical value, and the number-format presentation uses the workbook epoch if an applicable resolved style and locale are available, otherwise displaying the authored text. The 1900/1904 epoch is used by cold calculation for literal values and formula-cache fallback; unsupported forms remain unsupported rather than being converted to a guessed value.

The set-cell, insert-cell, and insert-sheet JSON definitions and GraphQL cell-kind enum include the new variant. Scalar array-cache admission and its associated schema include it. The two other Rust packages with exhaustive matches, sequence exchange and FEM exchange, preserve its lexical text in their existing text projections.

Validation completed:

- `iso-date-model-native.py` compiles the actual typed-value extraction, XML construction and calculation cached-value functions with minimal mocked XML/runtime surroundings. It checks valid and malformed authored values, cached XML type, both epochs and offset refusal (run 20261227T144258485Z-78220-ju0a3b).
- `iso-date-model-openpyxl.py` independently writes and reads an OOXML `t="d"` formula cache and authored date under both epochs (run 20261227T144133503Z-67424-itbvb6).
- `iso-date-schema-oracle.py` uses Python jsonschema to validate direct and formula-cached date variants and reject malformed object shapes in all three mirrored mutation schemas (run 20261227T144448997Z-92518-2u6oyq).
- Added Rust laws `iso_cells_and_formula_cache_preserve_authored_values`, `iso_date_inputs_recalculate_using_workbook_epoch`, `native_clipboard_preserves_iso_cell_type_and_authored_text` and `array_cache_admits_an_authored_iso_result`, sharing the neutral date fixture where applicable. These are registered through their existing modules but have not run in Cargo; no duplicate heavy request was submitted.

The native probe does not replace a compiled model, mounted Store or actual app import/export test. The paid retained numeric literal cursor currently classifies `t="d"` as unsupported and does not receive an authenticated workbook epoch; user-visible retained recalculation therefore remains a separate integration task. The range packet retains ordinary date values, but formula-cache transport, managed clipboard, bounded write planning, strict/transitional mounted journeys and unstyled date presentation are not proven end to end. Malformed strings are preserved as authored type without numeric conversion. Negative serial date formatting remains outside the existing formatter. `rustfmt` was unavailable through the light tool environment; its attempted parser check did not run.

This supersedes the earlier codec-only status in `iso-date-codec.md`; it does not claim release readiness.

The actual range-cache source also passed a native bounded admission/cancellation probe with a mock model enum (run 20261227T144659308Z-8548-cwuh4c).
