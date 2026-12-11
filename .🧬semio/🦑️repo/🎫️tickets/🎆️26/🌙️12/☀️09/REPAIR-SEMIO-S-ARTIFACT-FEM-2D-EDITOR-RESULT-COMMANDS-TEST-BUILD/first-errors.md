# 🩹 First Errors of `semio-s-artifact-fem-2d-editor-result-commands` (tests)

Workspace `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T09:34:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.toml --jobs 1 -p semio-s-artifact-fem-2d-engine -p semio-s-artifact-fem-2d-results-state -p semio-s-artifact-fem-2d-editor-results-window -p semio-s-artifact-fem-2d-editor-model-window -p semio-s-artifact-fem-2d-editor-result-commands -p semio-s-artifact-fem-2d-editor-commands -p semio-s-artifact-fem-2d-editor-panels -p semio-s-artifact-fem-2d-editor -p semio-s-artifact-fem-2d-editor-interaction -p semio-s-artifact-fem-2d-editor-terminology -p semio-s-artifact-fem-2d-editor-session -p semio-s-artifact-fem-2d-editor-session-catalog -p semio-s-artifact-fem-2d-editor-transient -p semio-s-artifact-fem-2d-viewer -p semio-s-artifact-fem-2d-io -p semio-s-artifact-fem-2d-snapshot-tests -p semio-s-artifact-fem-2d-model -p semio-s-artifact-fem-2d-diff -p semio-s-artifact-fem-2d-diff-document -p semio-s-artifact-fem-2d-guards -p semio-s-artifact-fem-2d-mutations -p semio-s-artifact-fem-2d-load -p semio-s-artifact-fem-2d-load-2 -p semio-s-artifact-fem-2d-analysis`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/./././../../../👁️set-result-display/🧪️tests/🔬️unit/🦀️.rs:17)

```text
error[E0433]: cannot find module or crate `semio_framework_async_macros` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/./././../../../👁️set-result-display/🧪️tests/🔬️unit/🦀️.rs:17:3
   |
17 | #[semio_framework_async_macros::async_test]
   |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_async_macros`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/./././../../../👁️set-result-display/🧪️tests/🔬️unit/🦀️.rs:32)

```text
error[E0433]: cannot find module or crate `semio_framework_async_macros` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/./././../../../👁️set-result-display/🧪️tests/🔬️unit/🦀️.rs:32:3
   |
32 | #[semio_framework_async_macros::async_test]
   |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_async_macros`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/./././../../../👁️set-result-display/🧪️tests/🔬️unit/🦀️.rs:54)

```text
error[E0433]: cannot find module or crate `semio_framework_async_macros` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/./././../../../👁️set-result-display/🧪️tests/🔬️unit/🦀️.rs:54:3
   |
54 | #[semio_framework_async_macros::async_test]
   |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_async_macros`
```
