# XLSX iterative formula dependency evaluation

2026-12-22. Item 1 of [lost-work-audit.md](lost-work-audit.md). Stage: `/private/tmp/claude-501/s/738254330466/scratchpad/dependency-chain` (5 files). Static work only: no Cargo, no compile, live tree unchanged.

## Restores

- `dependency-chain.rs` is mounted and `formula_value` calls `calculate_formula_chain`, so forward-referencing chains are claimed with explicit frames and evaluated from the far end.
- Laws `reverse_order_formula_chain_…` and `reverse_order_two_reference_chain_…` are back (`dependency-chain.json`); `general-chain.rs` is mounted as a module of `calculation_laws`, so no new Cargo target.
- One new law, `unread_references_back_to_the_formula_do_not_become_cycles`, with four cases in `general-chain.json`.

## Defects found in the unmounted file and fixed

Reading only; none was reproduced by running it.

| Defect | Effect | Fix |
|---|---|---|
| No origin pushed around evaluation or gates | argument-less `ROW()`/`COLUMN()` and implicit intersection would see the wrong cell | `at()` wraps both |
| Every argument of every function was prepared | a cell that is never read (`ROW(B1)`, untaken `IFS` case, unselected `INDEX` row) and refers back would be cached as unresolved | `prepare_call` schedules only certainly read arguments |
| `LET`, `LAMBDA` and invocations prepared everything, laziness included | same | `LET` prepares values and body in order, invocations their arguments, `LAMBDA` nothing |
| Unknown functions prepared their arguments | same | nothing prepared |
| Look-aheads were charged to the evaluation budget | formula preview (8192 units) could turn `Unsupported` for long sums | gates and area scans are unbilled; one parse charge per claimed cell bounds preparation |

Removed as useless: `Step::All`/`prepare_all`, the eta-reducer handling (`GROUPBY`/`PIVOTBY` are never evaluated on the scalar path, and a reducer name prepares nothing).

## Still recursive (left out)

- Chains through defined names.
- References reached only through a lookup or `INDEX` area, reference inspectors, `LAMBDA` bodies, or `LET` bindings used as later conditions.
- Array formulas and shaped functions.

Over-preparation remains possible where an aggregate stops at an error cell inside a range and a later cell of it refers back. That reference is already circular in a spreadsheet.

## Checked

- `rustfmt` parses the staged Rust files.
- `general-chain.json` expected values reproduced by its `python` expressions for the eight non-error cases. The four new cases are reasoned, not run against a third party.
- The 5 stage bases matched the live tree. The older `scratchpad/stage` also lists the calculation unit test file, but its copy equals the live file.

Not checked: type check, any test, stack depth at 8,192 links, the draft preview laws.

## Verify

| Package | Target |
|---|---|
| `semio-s-artifact-stdio-xlsx-base-calculation` | `--test calculation_laws`, `--test array_calculation_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base` | `--test formula_mutation_laws`, `--test mutation_laws`, `--test editor_laws` |

Land with `repo land /private/tmp/claude-501/s/738254330466/scratchpad/dependency-chain`.
