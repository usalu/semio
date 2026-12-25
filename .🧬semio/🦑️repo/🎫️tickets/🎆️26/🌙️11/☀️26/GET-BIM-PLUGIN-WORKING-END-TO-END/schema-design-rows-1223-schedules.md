# 🧾️ Schema rows for calculated schedule columns (item 22)

The evaluation exists (`A/🧬️schema/💡️inferences/🧾️calculated-columns`), but a schedule cannot store a formula yet.

## Field
- New variant `ScheduleKey::Calculated { name: String, formula: String }` (`📸️snapshot/🔍️properties-values`). Column order, `heading` and `total` then come from `ScheduleColumn` unchanged, and sort, filter and group can name the column.
- `formula` is stored canonical (`semio_framework_expression::print`), like family formulas.
- Follow-ups of the variant: JSON/GraphQL/proto/TS twins, SQLite snapshot (restore-listed files), `create-schedule` / `set-schedule`.

## Validity (`schedule_kit::schedule_problem`)
- Name not blank, not starting with `text:`, not a field token, unique among the columns.
- Formula parses. Cycles, types and unknown names are **not** refused: they are per-cell errors.

## Key text (`schedule-kit`, `schedule-kit-values`)
- `token()` of a calculated key is its name. `columns_text` / `parse_columns` need `name=formula`; formulas contain `,` (`max(a, b)`), so the column list must split outside parentheses and quotes.

## Table integration
- Today the crate post-processes a `ScheduleTable` (`calculated_schedule`), so it cannot sort, filter or group by a calculated column.
- Once the key exists: evaluate per line inside `schedules::table::table_over`, before filtering. The crate depends on the quantities crate, so the row evaluator has to move into the schedules module then (that crate already reaches `semio_framework_expression`); the post-processing entry point goes away.
- `ScheduleCell` has no unit and no error variant. The window, CSV, sheet and PDF need both: add `Error { code }` and a unit per column (or per cell).
- While quantities are stale (`schedules::live`), cells computed from unmeasured values are empty, so the formula reports `missing-value`.

## Limits
- Mass and U-value are plain numbers (the engine has no such kind); property numbers lose their unit, because `ScheduleCell` drops it.
- `round`, `floor`, `ceil` take plain numbers only: `round(area / 1 m2 * 100) / 100`.
