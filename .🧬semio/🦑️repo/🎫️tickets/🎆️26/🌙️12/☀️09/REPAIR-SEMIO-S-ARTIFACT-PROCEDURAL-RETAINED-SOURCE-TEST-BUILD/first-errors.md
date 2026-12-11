# 🩹 First Errors of `semio-s-artifact-procedural-retained-source` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:38:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.toml --jobs 1 -p semio-s-procedural-core-semantic-ui -p semio-s-procedural-core-generation-sqlite -p semio-s-procedural-core-generation-sqlite-native -p semio-s-procedural-core-generation-sqlite-test-support -p semio-s-artifact-procedural-retained-source`

## Error 1 (🧵️retained-source/📦️packages/🦀️rust/../../../🌊️flow-source/🧪️caller/🦀️.rs:2)

```text
error[E0432]: unresolved import `semio_framework_job::OriginalJobFixtureCaller`
 --> 🧵️retained-source/📦️packages/🦀️rust/../../../🌊️flow-source/🧪️caller/🦀️.rs:2:27
  |
2 | use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,StepContext,OriginalTurnFailure,OperationId,Generation,clos...
  |                           ^^^^^^^^^^^^^^^^^^^^^^^^ no `OriginalJobFixtureCaller` in the root
  |
help: a similar name exists in the module
  |
2 - use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,StepContext,OriginalTurnFailure,OperationId,Generation,close_original_effect_step};
2 + use semio_framework_job::{OriginalJobReturnClaim,OriginalJobDecodeOwner,StepContext,OriginalTurnFailure,OperationId,Generation,close_original_effect_step};
  |
```
