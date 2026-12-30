# Direct-entry validation stop inputs

The language-neutral case table covers twelve whole-number between cases: inclusive bounds, non-integral and out-of-range values, omitted and false alert flags, warning and omitted stop style, blank permission, and targeting two disjoint ranges. The companion JSON Schema validates the authored shape.

The executable Python probe round-trips each case through an in-memory openpyxl workbook and checks worksheet XML, metadata, range membership and cell values. It applies a separate literal comparison model to the retrieved values; openpyxl does not enforce validation or show Excel alerts, so this is not evidence of Excel UI behavior or a product implementation. Both the schema check (Ajv) and all twelve probe cases passed. No product files were changed and no managed build ran.

SHA-256 at verification:

- data-validation-stop-cases.schema.json: 5cae0d673249b06cbd05a98c6d17f800076309565303114fedd96b0f72c8e300
- data-validation-stop-cases.json: 188a754f62e548e8fa40bd0b055c943fd1561243302dba353669ae4dddbd8df9
- data-validation-stop-oracle.py: d77f6d08e9762cba703b9de47232437768f7c2f3f5bee750203e23ef5dcd7c5c
