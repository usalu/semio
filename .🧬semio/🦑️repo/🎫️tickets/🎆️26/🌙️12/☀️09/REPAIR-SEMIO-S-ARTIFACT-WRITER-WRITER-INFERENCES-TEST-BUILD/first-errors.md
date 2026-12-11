# 🩹 First Errors of `semio-s-artifact-writer-writer-inferences` (tests)

Workspace `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T00:49:29Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml --jobs 1 -p semio-s-artifact-writer-writer-v1 -p semio-s-artifact-writer-writer-typing-fold -p semio-s-artifact-writer-writer-editor -p semio-s-artifact-writer-writer-operations -p semio-s-artifact-writer-writer-tests-2 -p semio-s-artifact-writer-writer-inferences -p semio-s-artifact-writer-writer-schema -p semio-s-artifact-writer-writer-tests -p semio-s-artifact-writer-writer-rename-writer -p semio-s-artifact-writer-writer`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0425]: cannot find function `diff_set_snapshot` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:10:62
   |
10 |     let diffs = vec![diff_set_text("hello", "jack", "jack"), diff_set_snapshot(&jack_snapshot()), WriterDiff::default()];
   |                                                              ^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:21)

```text
error[E0425]: cannot find function `diff_set_snapshot` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:21:62
   |
21 |     let diffs = vec![diff_set_text("hello", "jack", "jack"), diff_set_snapshot(&jack_snapshot()), WriterDiff::default()];
   |                                                              ^^^^^^^^^^^^^^^^^ not found in this scope
```
