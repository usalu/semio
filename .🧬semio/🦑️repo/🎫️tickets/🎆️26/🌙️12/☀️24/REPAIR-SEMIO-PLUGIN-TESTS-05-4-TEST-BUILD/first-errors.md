# 🩹 First Errors of `semio-plugin-tests-05-4` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T11:01:48Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:5)

```text
error[E0432]: unresolved import `semio_plugin_decl_tool_records`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:5:5
  |
5 | use semio_plugin_decl_tool_records::{ArtifactToolPublicContract,ToolOwnerWitness};
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
  |
help: there is a crate or module with a similar name
  |
5 - use semio_plugin_decl_tool_records::{ArtifactToolPublicContract,ToolOwnerWitness};
5 + use semio_plugin_decl_tool_contract::{ArtifactToolPublicContract,ToolOwnerWitness};
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:18)

```text
error[E0432]: unresolved import `semio_plugin_decl_viewer_actions`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:18:5
   |
18 | use semio_plugin_decl_viewer_actions::EphemeralSnapshot;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_viewer_actions`
   |
help: there is a crate or module with a similar name
   |
18 - use semio_plugin_decl_viewer_actions::EphemeralSnapshot;
18 + use semio_plugin_decl_views::EphemeralSnapshot;
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:24)

```text
error[E0432]: unresolved import `semio_plugin_decl_viewer_actions`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:24:5
   |
24 | use semio_plugin_decl_viewer_actions::TransactionPrepareOutcome;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_viewer_actions`
   |
help: there is a crate or module with a similar name
   |
24 - use semio_plugin_decl_viewer_actions::TransactionPrepareOutcome;
24 + use semio_plugin_decl_views::TransactionPrepareOutcome;
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:84)

```text
error[E0432]: unresolved import `semio_plugin_decl_tool_records`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs:84:5
   |
84 | use semio_plugin_decl_tool_records::{ArtifactToolPublicationContract,ArtifactToolPublicationLane,ArtifactToolRawInput,ReservedJobOut...
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_decl_tool_records`
   |
help: there is a crate or module with a similar name
   |
84 - use semio_plugin_decl_tool_records::{ArtifactToolPublicationContract,ArtifactToolPublicationLane,ArtifactToolRawInput,ReservedJobOutcomes};
84 + use semio_plugin_decl_tool_contract::{ArtifactToolPublicationContract,ArtifactToolPublicationLane,ArtifactToolRawInput,ReservedJobOutcomes};
   |
```
