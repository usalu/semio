# ⚖️ Settled semantics

Settles `conformance/ambiguities.md`. Where documents differ: this file, then the engine crate's `README.md`, then the other contracts. Points not listed follow the engine README, and where that is silent the recommended reading of the ambiguity list.

1. **Order (A1, A18, A23).** The engine README defines canonical order, match limits and `selected`. `selected` applies in mode `once` only.
2. **Steps that change nothing (A16).** A match whose application would leave the graph unchanged is skipped and not counted, in every mode. `exhaustive` is `converged` when no remaining match changes anything. An empty rule and a satisfied `ensure` therefore converge. Skipping is budgeted like all other work.
3. **Cycle comparison (A20).** Element ids never count. `name`, `x`, `y`, `width` and `height` count only if the rule reads or assigns that field. Everything else counts.
4. **`ensure` (A12, A13, A15).** Each connected group of ensured elements is reused or created as a whole. It is reused only if all its nodes and edges, including edges to preserved elements, exist with equal kinds, ports, endpoints and assigned values. A later match of the same step may reuse what an earlier one created.
5. **Forbidden groups.** `Rule.forbidden` is `Vec<ForbiddenPattern { group: String, pattern: PatternGraph }>`, so a miss can name its group.
6. **Logic on other values (A25).** Only `true` is true. `not`, `and` and `or` always give a boolean, so `not x.absent` holds.
7. **Depth (A26).** The text limit of 32 counts brackets, calls, lists and prefix operators, not operator chains. The engine refuses expression trees deeper than 512, which every accepted text stays below.
8. **Degree (A29).** `Expression::Degree { var }` replaces a function call with a variable argument. A self loop counts once. An edge variable gives `null`. It is read before the step.
9. **Values (A27, A28).** As recommended in the ambiguity list.
10. **Miss reasons (A30, A31).** Precedence as recommended: kind missing, port missing, no candidate, not connected, not injective, forbidden, condition false, dangling.
11. **Default limits.** 1,000 steps, 16,384 elements, 4,096 matches, as in `rule-record.md`.
12. **Diagnostics.** `invalid-expression` is added for text that does not parse. `property-missing` and `type-mismatch` are removed.
13. **Invalid value for a node field (A35).** `x`, `y`, `width` and `height` accept finite numbers, `name` accepts text. Any other value, including `null`, leaves the field as it is, and the run reports the warning `invalid-field-value` once per assignment through `Rewrite::warnings()`. The run continues. A field write that is ignored counts as no change.
14. **Skipping in mode `all` (A33).** Whether a match changes anything is tested against the graph as the step has it so far.
15. **Match limit (A34).** Matches that change nothing count towards `limits.matches`, because finding them is work too.
16. **The rest (A36 to A40).** As recommended in the ambiguity list.
17. **Warning on a skipped match (A41).** Yes. The warning tells the user why nothing happened.
18. **`ensure` with an invalid field value (A42).** The invalid assignment is ignored in the comparison too, so the element can be reused.
