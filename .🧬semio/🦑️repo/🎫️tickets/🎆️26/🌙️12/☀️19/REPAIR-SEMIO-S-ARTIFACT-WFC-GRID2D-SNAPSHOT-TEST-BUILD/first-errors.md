# 🩹 First Errors of `semio-s-artifact-wfc-grid2d-snapshot` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m13 at 2026-12-19T04:31:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml --jobs 4 -p semio-s-artifact-wfc-grid2d-v1 -p semio-s-artifact-wfc-grid2d-inferences -p semio-s-artifact-wfc-grid2d-schema -p semio-s-artifact-wfc-grid2d-snapshot -p semio-s-artifact-wfc-grid2d-diff -p semio-s-artifact-wfc-grid2d-create-tile -p semio-s-artifact-wfc-grid2d-tests-cuts-pinned-corner -p semio-s-artifact-wfc-grid2d-rule-mutations -p semio-s-artifact-wfc-grid2d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:17)

```text
error[E0432]: unresolved import `crate::schema::snapshot::WfcSolver2d`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:17:111
   |
17 | ...tion2d, WfcPinnedCell2d, WfcSolver2d, WfcTile2d, WfcTileMedia2d, WFC_GRID2D_DOCUMENT_SCHEMA};
   |                             ^^^^^^^^^^^ no `WfcSolver2d` in `standards::v1::subsets::any::schema::snapshot`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:13)

```text
error[E0425]: cannot find type `WfcSolver2d` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:13:37
   |
13 | fn solver(doc:FloatRow<'_>)->Result<WfcSolver2d,ValueError>{let heuristic=WfcHeuristic2d::parse(doc.text(9)?).ok_or_else(||invalid("...
   |                                     ^^^^^^^^^^^ not found in this scope
   |
help: you might be missing a type parameter
   |
13 | fn solver<WfcSolver2d>(doc:FloatRow<'_>)->Result<WfcSolver2d,ValueError>{let heuristic=WfcHeuristic2d::parse(doc.text(9)?).ok_or_else(||invalid("grid2d solver heuristic differs"))?;let kind=WfcRestartKind2d::parse(doc.text(11)?).ok_or_else(||invalid("grid2d solver restart kind differs"))?;let value=WfcSolver2d{heuristic,max_backtracks:optional_decimal(doc,10)?,restart:WfcRestart2d{kind,base:optional_decimal(doc,12)?,factor:optional_decimal(doc,13)?.map(f64::from_bits)},max_attempts:word(doc,14)?};if value.refusal().is_some(){return Err(invalid("grid2d solver settings differ"))}Ok(value)}
   |          +++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:13)

```text
error[E0422]: cannot find struct, variant or union type `WfcSolver2d` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:13:288
   |
13 | ...id2d solver restart kind differs"))?;let value=WfcSolver2d{heuristic,max_backtracks:optional_decimal(doc,10)?,restart:WfcRestart2...
   |                                                   ^^^^^^^^^^^ not found in this scope
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:13)

```text
error[E0422]: cannot find struct, variant or union type `WfcRestart2d` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:13:359
   |
13 | ..._backtracks:optional_decimal(doc,10)?,restart:WfcRestart2d{kind,base:optional_decimal(doc,12)?,factor:optional_decimal(doc,13)?.m...
   |                                                  ^^^^^^^^^^^^ not found in this scope
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🛬️native/🦀️.rs:36)

```text
error[E0560]: struct `component::Grid2dSnapshot` has no field named `solver`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🛬️native/🦀️.rs:36:242
   |
36 | ...riodic_y,tiles,rules,pinned,masked,solver:parsed.solver})
   |                                       ^^^^^^ `component::Grid2dSnapshot` does not have this field
   |
   = note: all struct fields are already assigned
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🛬️native/🦀️.rs:50)

```text
error[E0609]: no field `solver` on type `&component::Grid2dSnapshot`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🛬️native/🦀️.rs:50:202
   |
50 | ...dic_y:s.periodic_y,tiles,rules,pinned,masked,solver:s.solver}.__dsl_to_record_controlled(c)
   |                                                          ^^^^^^ unknown field
   |
   = note: available fields are: `schema`, `seed`, `width`, `height`, `cell_width` ... and 7 others
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:203)

```text
error[E0609]: no field `solver` on type `&component::Grid2dSnapshot`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:203:26
    |
203 |         solver: document.solver,
    |                          ^^^^^^ unknown field
    |
    = note: available fields are: `schema`, `seed`, `width`, `height`, `cell_width` ... and 7 others
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:214)

```text
error[E0560]: struct `component::Grid2dSnapshot` has no field named `solver`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/././././././../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs:214:9
    |
214 |         solver: parsed.solver,
    |         ^^^^^^ `component::Grid2dSnapshot` does not have this field
    |
    = note: all struct fields are already assigned
```
