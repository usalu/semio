# 🩹 First Errors of `semio-plugin-tests-05-5` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T22:49:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:4)

```text
error[E0432]: unresolved import `semio_plugin_decl_tool_records`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:4:5
  |
4 | use semio_plugin_decl_tool_records::{ArtifactToolPublicContract,ToolOwnerWitness};
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
  |
help: there is a crate or module with a similar name
  |
4 - use semio_plugin_decl_tool_records::{ArtifactToolPublicContract,ToolOwnerWitness};
4 + use semio_plugin_decl_tool_contract::{ArtifactToolPublicContract,ToolOwnerWitness};
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:17)

```text
error[E0432]: unresolved import `semio_plugin_decl_viewer_actions`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:17:5
   |
17 | use semio_plugin_decl_viewer_actions::EphemeralSnapshot;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_viewer_actions`
   |
help: there is a crate or module with a similar name
   |
17 - use semio_plugin_decl_viewer_actions::EphemeralSnapshot;
17 + use semio_plugin_decl_views::EphemeralSnapshot;
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:23)

```text
error[E0432]: unresolved import `semio_plugin_decl_viewer_actions`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:23:5
   |
23 | use semio_plugin_decl_viewer_actions::TransactionPrepareOutcome;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_viewer_actions`
   |
help: there is a crate or module with a similar name
   |
23 - use semio_plugin_decl_viewer_actions::TransactionPrepareOutcome;
23 + use semio_plugin_decl_views::TransactionPrepareOutcome;
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:83)

```text
error[E0432]: unresolved import `semio_plugin_decl_tool_records`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:83:5
   |
83 | use semio_plugin_decl_tool_records::{ArtifactToolPublicationContract,ArtifactToolPublicationLane,ArtifactToolRawInput,ReservedJobOut...
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
   |
help: there is a crate or module with a similar name
   |
83 - use semio_plugin_decl_tool_records::{ArtifactToolPublicationContract,ArtifactToolPublicationLane,ArtifactToolRawInput,ReservedJobOutcomes};
83 + use semio_plugin_decl_tool_contract::{ArtifactToolPublicationContract,ArtifactToolPublicationLane,ArtifactToolRawInput,ReservedJobOutcomes};
   |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/📋️clipboard-and-retained-command-fixtures/🦀️.rs:9)

```text
error[E0433]: cannot find module or crate `semio_plugin_decl_tool_records` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/📋️clipboard-and-retained-command-fixtures/🦀️.rs:9:23
  |
9 |         pub outcomes: semio_plugin_decl_tool_records::ReservedJobOutcomes,
  |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
  |
help: there is a crate or module with a similar name
  |
9 -         pub outcomes: semio_plugin_decl_tool_records::ReservedJobOutcomes,
9 +         pub outcomes: semio_plugin_decl_tool_contract::ReservedJobOutcomes,
  |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:4)

```text
error[E0432]: unresolved import `semio_plugin_decl_tool_records`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:4:5
  |
4 | use semio_plugin_decl_tool_records::{ArtifactToolPublicContract,ToolOwnerWitness};
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
  |
help: there is a crate or module with a similar name
  |
4 - use semio_plugin_decl_tool_records::{ArtifactToolPublicContract,ToolOwnerWitness};
4 + use semio_plugin_decl_tool_contract::{ArtifactToolPublicContract,ToolOwnerWitness};
  |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:17)

```text
error[E0432]: unresolved import `semio_plugin_decl_viewer_actions`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:17:5
   |
17 | use semio_plugin_decl_viewer_actions::EphemeralSnapshot;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_viewer_actions`
   |
help: there is a crate or module with a similar name
   |
17 - use semio_plugin_decl_viewer_actions::EphemeralSnapshot;
17 + use semio_plugin_decl_views::EphemeralSnapshot;
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:23)

```text
error[E0432]: unresolved import `semio_plugin_decl_viewer_actions`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥦️tests-05-5/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs:23:5
   |
23 | use semio_plugin_decl_viewer_actions::TransactionPrepareOutcome;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_viewer_actions`
   |
help: there is a crate or module with a similar name
   |
23 - use semio_plugin_decl_viewer_actions::TransactionPrepareOutcome;
23 + use semio_plugin_decl_views::TransactionPrepareOutcome;
   |
```
