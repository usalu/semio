# 🩹 First Errors of `semio-plugin-tests-20` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:22:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:63)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:63:9
   |
63 |     use semio_framework_value::{retained_clone::RetainedCloneGrant, RetirementDemand};
   |         ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
   |
help: there is a crate or module with a similar name
   |
63 -     use semio_framework_value::{retained_clone::RetainedCloneGrant, RetirementDemand};
63 +     use semio_framework_job::{retained_clone::RetainedCloneGrant, RetirementDemand};
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:64)

```text
error[E0433]: cannot find module or crate `semio_plugin_ownership` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:64:9
   |
64 |     use semio_plugin_ownership::bounded_ownership::{plugin_grant_funds, plugin_grant_shortfall};
   |         ^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_ownership`
   |
   = help: if you wanted to use a crate named `semio_plugin_ownership`, use `cargo add semio_plugin_ownership` to add it to your `Cargo.toml`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:63)

```text
error[E0432]: unresolved import `semio_framework_value`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:63:9
   |
63 |     use semio_framework_value::{retained_clone::RetainedCloneGrant, RetirementDemand};
   |         ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
   |
help: there is a crate or module with a similar name
   |
63 -     use semio_framework_value::{retained_clone::RetainedCloneGrant, RetirementDemand};
63 +     use semio_framework_job::{retained_clone::RetainedCloneGrant, RetirementDemand};
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:21)

```text
error[E0425]: cannot find value `ARTIFACT_COMMAND_FAULT_DETAIL_MAXIMUM_BYTES` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-20/../../🧵️retained-command/🧪️tests/🔬️unit/🦀️.rs:21:36
   |
21 |     assert!(detail.len() <= crate::ARTIFACT_COMMAND_FAULT_DETAIL_MAXIMUM_BYTES);
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🏛️owner/../🦀️.rs:6:1
   |
 6 | pub const ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES: usize = 512;
   | ---------------------------------------------------------- similarly named constant `ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES` defined here
   |
help: a constant with a similar name exists
   |
21 -     assert!(detail.len() <= crate::ARTIFACT_COMMAND_FAULT_DETAIL_MAXIMUM_BYTES);
21 +     assert!(detail.len() <= crate::ARTIFACT_COMMAND_CHECKPOINT_MAXIMUM_BYTES);
   |
```
