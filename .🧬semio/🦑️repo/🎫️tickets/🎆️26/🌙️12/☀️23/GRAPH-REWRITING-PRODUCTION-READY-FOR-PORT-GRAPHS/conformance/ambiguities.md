# 🌫️ What is still open

A1 to A40 are settled by `../semantics-decisions.md` and the engine crate's `README.md`. Order of authority: decisions, engine README, other contracts.

## Contradictions between the decisions and the engine README

The decisions win in every row; the README needs the change.

| Topic | Engine README | `semantics-decisions.md` |
|---|---|---|
| Default limits | 1000 steps, 100000 elements, 10000 matches | 1,000, 16,384, 4,096 (11) |
| Matches that change nothing | not mentioned; `exhaustive` converges only "when there is no match", so an empty rule would cycle with period 1 | skipped in every mode (2) |
| Cycle comparison | always keeps name, x, y, width, height | only fields the rule reads or assigns (3) |
| `ensure` | each element binds the smallest-id equal element on its own | each connected group is reused or created as a whole (4) |
| Condition errors | `and`, `or` take booleans; `property-missing`, `type-mismatch` | total evaluation, both codes removed (6, 9, 12) |
| Assignment errors | an error gives `refused` with its code | evaluation cannot fail, `null` removes (`expression-language.md`, 12) |
| Expression forms | no `in`, no calls, no `degree` | `Call`, `In`, `Degree { var }` (8) |
| Diagnostics | no `invalid-expression` | added (12) |
| Invalid node field value | an error gives `refused` | field kept, warning `invalid-field-value`, run continues (13) |
| Warnings of a run | no `Rewrite::warnings()`, no `invalid-field-value` in the table | both added (13) |

## Gaps neither document closes

| Id | Open point | Reading the oracle uses |
|---|---|---|
| A41 | Is `invalid-field-value` reported for a match that is then skipped because the ignored write was its only effect? | Yes: the assignment was evaluated and ignored. One case. Also the `element` of the warning: the assigned variable. |
| A42 | May an `ensure` element be reused when one of its assignments to a node field has an invalid value? | Untested and never generated. |
