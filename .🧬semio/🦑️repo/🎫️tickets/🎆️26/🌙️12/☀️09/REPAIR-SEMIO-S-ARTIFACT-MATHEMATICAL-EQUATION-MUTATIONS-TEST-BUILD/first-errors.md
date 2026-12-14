# 🩹 First Errors of `semio-s-artifact-mathematical-equation-mutations` (tests)

Workspace `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T08:16:51Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.toml --jobs 4 -p semio-s-artifact-mathematical-equation-editor -p semio-s-artifact-mathematical-equation-examples -p semio-s-artifact-mathematical-equation-inferences -p semio-s-artifact-mathematical-equation-schema -p semio-s-artifact-mathematical-equation-snapshot -p semio-s-artifact-mathematical-equation-mutations -p semio-s-artifact-mathematical-equation-leaf-tests -p semio-s-artifact-mathematical-equation-mut-family -p semio-s-artifact-mathematical-equation-update-graph -p semio-s-artifact-mathematical-equation`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🧪️tests/🧪️node-drag-history/🦀️.rs:27)

```text
error[E0433]: cannot find `node_drag_history` in `app`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🧪️tests/🧪️node-drag-history/🦀️.rs:27:24
   |
27 |     semio_plugin::app::node_drag_history::assert_node_drag_edits_replay_like_a_fresh_fold("mathematical", MATH_DOCUMENT_SCHEMA, &bas...
   |                        ^^^^^^^^^^^^^^^^^ could not find `node_drag_history` in `app`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../➗️equation/🧬️schema/🧬️mutations/🎚️change/🧪️tests/🧪️raises/🦀️.rs:66)

```text
error[E0609]: no field `notation` on type `&EquationDiff`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../➗️equation/🧬️schema/🧬️mutations/🎚️change/🧪️tests/🧪️raises/🦀️.rs:66:18
   |
66 |     assert!(diff.notation.is_none() && diff.results.is_none() && diff.computed.is_none(), "change-coefficient must leave every compo...
   |                  ^^^^^^^^ unknown field
   |
   = note: available fields are: `directed`, `algorithm`, `algorithm_seed`, `nodes`, `edges` ... and 2 others
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../➗️equation/🧬️schema/🧬️mutations/🎚️change/🧪️tests/🧪️raises/🦀️.rs:66)

```text
error[E0609]: no field `results` on type `&EquationDiff`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../➗️equation/🧬️schema/🧬️mutations/🎚️change/🧪️tests/🧪️raises/🦀️.rs:66:45
   |
66 |     assert!(diff.notation.is_none() && diff.results.is_none() && diff.computed.is_none(), "change-coefficient must leave every compo...
   |                                             ^^^^^^^ unknown field
   |
   = note: available fields are: `directed`, `algorithm`, `algorithm_seed`, `nodes`, `edges` ... and 2 others
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../➗️equation/🧬️schema/🧬️mutations/🎚️change/🧪️tests/🧪️raises/🦀️.rs:66)

```text
error[E0609]: no field `computed` on type `&EquationDiff`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../➗️equation/🧬️schema/🧬️mutations/🎚️change/🧪️tests/🧪️raises/🦀️.rs:66:71
   |
66 |     assert!(diff.notation.is_none() && diff.results.is_none() && diff.computed.is_none(), "change-coefficient must leave every compo...
   |                                                                       ^^^^^^^^ unknown field
   |
   = note: available fields are: `directed`, `algorithm`, `algorithm_seed`, `nodes`, `edges` ... and 2 others
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:290)

```text
error[E0609]: no field `notation` on type `&EquationDiff`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:290:28
    |
290 |     assert!(outcome.diff().notation.is_some() && outcome.diff().results.is_some() && outcome.diff().computed.is_some(), "a graph-sc...
    |                            ^^^^^^^^ unknown field
    |
    = note: available fields are: `directed`, `algorithm`, `algorithm_seed`, `nodes`, `edges` ... and 2 others
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:290)

```text
error[E0609]: no field `results` on type `&EquationDiff`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:290:65
    |
290 |     assert!(outcome.diff().notation.is_some() && outcome.diff().results.is_some() && outcome.diff().computed.is_some(), "a graph-sc...
    |                                                                 ^^^^^^^ unknown field
    |
    = note: available fields are: `directed`, `algorithm`, `algorithm_seed`, `nodes`, `edges` ... and 2 others
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:290)

```text
error[E0609]: no field `computed` on type `&EquationDiff`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:290:101
    |
290 |     assert!(outcome.diff().notation.is_some() && outcome.diff().results.is_some() && outcome.diff().computed.is_some(), "a graph-sc...
    |                                                                                                     ^^^^^^^^ unknown field
    |
    = note: available fields are: `directed`, `algorithm`, `algorithm_seed`, `nodes`, `edges` ... and 2 others
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:139)

```text
error[E0609]: no field `notation` on type `&EquationDiff`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🕸️graph/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🧭️graph-settings-and-node-create/🦀️.rs:139:18
    |
139 |     assert!(diff.notation.is_some() && diff.results.is_some() && diff.computed.is_some(), "a graph-scoped equation mutation regener...
    |                  ^^^^^^^^ unknown field
    |
    = note: available fields are: `directed`, `algorithm`, `algorithm_seed`, `nodes`, `edges` ... and 2 others
```
