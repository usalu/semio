# 🩹 First Errors of `semio-plugin-window-config` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:14:08Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient -p semio-plugin-identity -p semio-plugin-transient-publication -p semio-os-shell -p semio-os-kernel-dsl-derive -p semio-os-kernel-dsl-derive-expand`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📦️packages/🦀️rust/../../../../../../../../🔨️modules/🧵️job/🕰️clock-identity-and-budget/🧪️tests/🔁️commit-policy/🦀️.rs:3)

```text
error[E0432]: unresolved imports `crate::validate_commit_with`, `crate::CommitPolicy`, `crate::CommitValidation`, `crate::Generation`, `crate::Operation`, `crate::OperationId`, `crate::RevisionId`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📦️packages/🦀️rust/../../../../../../../../🔨️modules/🧵️job/🕰️clock-identity-and-budget/🧪️tests/🔁️commit-policy/🦀️.rs:3:13
  |
3 | use crate::{validate_commit_with, CommitPolicy, CommitValidation, Generation, Operation, OperationId, RevisionId};
  |             ^^^^^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^  ^^^^^^^^^^  ^^^^^^^^^  ^^^^^^^^^^^  ^^^^^^^^^^ no `RevisionId` in the root
  |             |                     |             |                 |           |          |
  |             |                     |             |                 |           |          no `OperationId` in the root
  |             |                     |             |                 |           no `Operation` in the root
  |             |                     |             |                 no `Generation` in the root
  |             |                     |             no `CommitValidation` in the root
  |             |                     no `CommitPolicy` in the root
  |             no `validate_commit_with` in the root
  |
  = help: consider importing this enum instead:
          semio_framework_job::CommitPolicy
  = help: consider importing this enum instead:
          semio_framework_job::CommitValidation
  = help: consider importing one of these structs instead:
          semio_framework_job::Generation
          semio_framework_trace::Generation
  = help: consider importing one of these items instead:
          semio_framework_job::Operation
          semio_framework_job::OriginalConstructionOrigin::Operation
  = help: consider importing one of these structs instead:
          semio_framework_job::OperationId
          semio_framework_trace::OperationId
  = help: consider importing this struct instead:
          semio_framework_job::RevisionId
```
