# One argument abstraction for array parameters (design, not built)

Pivot agent, 23 December 2026. Facts read in `features-large`; nothing here is compiled.

## Today
- Each function reads its arguments itself through `Calc::operand` (`Operand::Value` or `Operand::Area`) or `array_calculation::worksheet_array_values`. About 50 places match on `Operand`.
- `computed_array` (calculation `🦀️.rs`) covers array functions and operators over them for ROWS, COLUMNS, INDEX, COUNT, COUNTA, CONCAT, TEXTJOIN, LARGE, SMALL and exact MATCH only.
- `SUM((A1:A3>0)*B1:B3)` typed in a cell is stored as a plain formula: `dynamic_expression` (`✏️editor/automatic-spill.rs`) answers `false` for SUM, AVERAGE, MAX, MIN, PRODUCT, COUNT, COUNTA, ROWS, COLUMNS and MODE without looking at their arguments. Excel would read such a cell with implicit intersection (shown with `@`). By reading, we give `#VALUE!`.

## Design
1. `Argument { rows, cols, source }`, `source` = `Reference(Area)` (clipped to the filled lines, the rest counted as one repeated blank) or `Computed(Vec<Eval<Val>>)`, with `at(index)` and a sparse walk over filled positions.
2. `Calc::array_argument(home, expr) -> Eval<Argument>` is the only way an array parameter is read; `Operand::Area` stays for reference-only parameters.
3. Array semantics belong to the cell, not the function: they apply where the formula is stored as an array (`t="array"`, with `cm` for dynamic). A plain formula keeps implicit intersection. Files from Excel then keep their values.
4. Typing: the editor stores a formula as a dynamic array (`cm`) whenever any array parameter receives a range under an operator or a scalar function, also under SUM and the other names above. `dynamic_expression` becomes a walk over the signature table.
5. `signatures.json` gains, per parameter, `scalar`, `array` or `reference`; the reference-only functions are thereby listed, and the table law is generated from it (500 entries).
6. Aligned folds (SUMPRODUCT, criteria products) stay one pass: walk the union of filled positions of all reference arguments, blanks as runs, as the deleted `✖️range-product` did.

## Order
Signature kinds and their law; `Argument` with reference and computed sources; move consumers family by family (aggregates, lookups, statistics, financial); editor storage and save/reopen law with `cm`; performance law for three whole columns over 100,000 rows. The calculation crate has about 30 KB free: the abstraction and the array evaluator should become their own module split before the consumers move.
