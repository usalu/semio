# 🧮️ Built: item 22, calculated schedule columns

Status: **uncompiled**. No Rust test was run.

## Existing and reused
- `semio_framework_expression`: parser, dimension inference, evaluation, `evaluate_all` (cycles, blocked dependants). Reused as is, except for text joining.
- `📏️authored/📝️formula` only handles family formula text; the schedule kit and presets had no calculated columns.

## Changed: expression engine (`🧰️framework/🔨️modules/🧮️expression`)
- `+` joins two texts (`📏️kinds`, `🧮️evaluation`, Python oracle). Text with any other kind stays `operand-kind`.
- 3 evaluation and 2 kind fixtures added. Python re-check of all 447 + 348 cases: 0 mismatches. `networkx`, `jsonschema` and `referencing` are not installed, so they were stubbed: parameter-set and schema checks did not run.

## New crate `semio-s-artifact-bim-model-calculated-columns` (`A/🧬️schema/💡️inferences/🧾️calculated-columns`)
- `calculate`, `calculated_schedule`, `total_of`, `CalculatedColumn`, `CalculatedTable`, `CellError::label()` (en, de); schema in `🧬️schema/🔣️.json`.
- Formulas name columns by key token, other calculated columns by name, printed text as `` `text:width` ``.
- Errors stay per cell; a total over a failed cell is itself an error. Group, grand total and collapsed rows are summed from element results.

## Tests
- Fixture `🧪️tests/🧫️fixtures/📐️calculated` (7 cases), Rust test `🧪️tests/🔬️unit`.
- Oracle `python3 -I 🧪️tests/🐍️.py`: 7/7. It uses Python's `ast` with its own dependency walk and totals (standard library; no third-party spreadsheet engine installed or used). The parse-error code is taken from the fixture.

## Open
- Not reachable by a user yet: schema field, table integration, editor, CSV and sheets (see `schema-design-rows-1223-schedules.md`).
- Workspace member row in `registry-rows-1223.md`.
- No TypeScript twin of the evaluator.
