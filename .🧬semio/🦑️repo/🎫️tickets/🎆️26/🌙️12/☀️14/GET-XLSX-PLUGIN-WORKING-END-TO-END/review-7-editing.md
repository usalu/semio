# Review 7, editing area: compile and borrow check by reading, 2026-12-22

Stage `Z/integration-7/tree`. `E` = XLSX base subset `✏️editor`. Nothing compiled or run; rustfmt parses the three edited files.

Read: `E/📋️clipboard` (with `🧹️clear`), `✍️written`, `🖌️fill`, `🚦️rules`, `🔢️typed-entry`, `🗂️table-formulas`, `🗃️data` (sort, filter, tables, job, view)
and their tests. Definitions were opened for the calls into the model, mutation, commands and framework crates on the paths that looked
at risk; not every framework UI builder and retained-job signature in the panel and job files was opened (they repeat their siblings').

## Fixed (test code only)

| File, line | Wrong | Fix |
|---|---|---|
| `E/🖌️fill/🧪️tests/🦀️.rs:74` | `.admit().unwrap()`: `MutationAdmission` has no `unwrap` (only the enum and `admit` exist). Compile error. | `let MutationAdmission::Admitted(outcome) = … else { panic!(…) }`. |
| `E/🚦️rules/🧪️tests/🦀️.rs` (two loops) | `ColdMutationKind::diff(mutation, …).diff`: `XlsxMutation` implements `ColdMutation`, not the per-leaf `ColdMutationKind`, and `MutationOutcome::diff` is a private field. Compile error. | Helper `applied` over `ColdMutation::diff(…).admit()` and `outcome.diff()`; imports `XlsxMutation`. |
| `E/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs` (editor wiring law) | Read cell B1 of a sheet `"Data"`; `base()` has only `Sheet1` and `Data!1`, so the helper's `unwrap` panics. | `"Sheet1"`, the source of the cut. |

No production code changed. No certain error found in it: the `Cow` borrows and closure signatures of `write_moved`, `plan_moved`,
`written` and the fill job that integration-5 doubts are consistent by reading; `RuleTransfer`, `annotations::moved`, `DataRefusal`,
the rules action ids and dialog builder match their definitions.

## Outside this area, not changed

Same compile error as the first row:
- `E/📌️annotate/🧪️tests/🦀️.rs:34`
- `E/🗂️sheets/🧪️tests/🦀️.rs:27`

## Behaviour and test doubts (not changed)

- `E/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs` now mounts `dense-cut.rs` and `formula-paste.rs`; `E/🧪️tests/🔌️mounted-store` has its own modules of
  those names. Their signatures match; whether their expected counts still hold is only known by running them.
- `clipboard::cut` is reached only by laws (integration-5 already says so).

## Not decidable by reading

- Trait bounds behind derives and macros (`RetireOwned`, `transient_root!`, `retained_command_factory_admission!`) for the session types.
- Unused-import warnings under the workspace lints.
