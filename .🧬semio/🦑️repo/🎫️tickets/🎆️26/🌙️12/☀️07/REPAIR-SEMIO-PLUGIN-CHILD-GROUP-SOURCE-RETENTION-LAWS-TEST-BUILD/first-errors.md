# 🩹 First Errors of `semio-plugin-child-group-source-retention-laws` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:54:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:77)

```text
error[E0599]: no method named `is_ready` found for struct `store::original_receiving::OriginalOperationReceiving<M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:77:25
   |
77 |         while !receiver.is_ready() {
   |                         ^^^^^^^^ method not found in `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>`
   |
  ::: 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:48:8
   |
48 |     fn is_ready(&self)->bool;
   |        -------- the method is available for `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `OpBinaryReceivingCursor` which provides `is_ready` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::store::OpBinaryReceivingCursor;
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:79)

```text
error[E0599]: no method named `step` found for struct `store::original_receiving::OriginalOperationReceiving<M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:79:33
   |
79 |             assert_eq!(receiver.step(&source, &mut native, grant.maximum_copy_bytes, denied).result.unwrap(), Default::default());
   |                                 ^^^^
   |
  ::: 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:37:8
   |
37 |     fn step(&mut self,source:&[u8],native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,body:usi...
   |        ---- the method is available for `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `OpBinaryReceivingCursor` which provides `step` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::store::OpBinaryReceivingCursor;
   |
help: there is a method `step_in` with a similar name
   |
79 |             assert_eq!(receiver.step_in(&source, &mut native, grant.maximum_copy_bytes, denied).result.unwrap(), Default::default());
   |                                     +++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:80)

```text
error[E0599]: no method named `step` found for struct `store::original_receiving::OriginalOperationReceiving<M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:80:37
   |
80 |             let progress = receiver.step(&source, &mut native, grant.maximum_copy_bytes, grant).result.unwrap();
   |                                     ^^^^
   |
  ::: 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:37:8
   |
37 |     fn step(&mut self,source:&[u8],native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,body:usi...
   |        ---- the method is available for `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `OpBinaryReceivingCursor` which provides `step` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::store::OpBinaryReceivingCursor;
   |
help: there is a method `step_in` with a similar name
   |
80 |             let progress = receiver.step_in(&source, &mut native, grant.maximum_copy_bytes, grant).result.unwrap();
   |                                         +++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:87)

```text
error[E0599]: no method named `take_into` found for struct `store::original_receiving::OriginalOperationReceiving<M>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:87:26
    |
 87 |         assert!(receiver.take_into(&mut output, grant).result.unwrap().fits(grant));
    |                          ^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:49:8
    |
 49 |     fn take_into(&mut self,recipient:&mut Option<M>,grant:semio_framework_value::RetainedCloneGrant)->semio_framework_value::Retain...
    |        --------- the method is available for `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `try_into` with a similar name, but with different arguments
   --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/core/src/convert/mod.rs:624:5
    |
624 |     fn try_into(self) -> Result<T, Self::Error>;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `OpBinaryReceivingCursor` which provides `take_into` is implemented but not in scope; perhaps you want to import it
    |
  1 + use crate::store::OpBinaryReceivingCursor;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:89)

```text
error[E0599]: no method named `terminal_is_empty` found for struct `store::original_receiving::OriginalOperationReceiving<M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:89:25
   |
89 |         while !receiver.terminal_is_empty() {
   |                         ^^^^^^^^^^^^^^^^^ method not found in `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>`
   |
  ::: 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:54:8
   |
54 |     fn terminal_is_empty(&self)->bool;
   |        ----------------- the method is available for `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `OpBinaryReceivingCursor` which provides `terminal_is_empty` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::store::OpBinaryReceivingCursor;
   |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:90)

```text
error[E0599]: no method named `close_demands` found for struct `store::original_receiving::OriginalOperationReceiving<M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:90:35
   |
90 |             let demand = receiver.close_demands(grant.maximum_copy_bytes).unwrap();
   |                                   ^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:50:8
   |
50 |     fn close_demands(&self,maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueErr...
   |        ------------- the method is available for `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: there is a method `demands` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:29:5
   |
29 |     fn demands(&self,source:&[u8],maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `OpBinaryReceivingCursor` which provides `close_demands` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::store::OpBinaryReceivingCursor;
   |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:92)

```text
error[E0599]: no method named `close_step` found for struct `store::original_receiving::OriginalOperationReceiving<M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:92:71
   |
92 | ...ch bank_run(&mut bank,grant,4,|effect|receiver.close_step(effect)).0{semio_framework_value::RetainedWorkPoll::Complete(turn)=>tur...
   |                                                   ^^^^^^^^^^ method not found in `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>`
   |
  ::: 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:53:8
   |
53 |     fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirem...
   |        ---------- the method is available for `store::original_receiving::OriginalOperationReceiving<config::mutations::TestConfigMutation>` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `OpBinaryReceivingCursor` which provides `close_step` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::store::OpBinaryReceivingCursor;
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:92)

```text
error[E0599]: no method named `progress` found for type `_` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧩️child-operations/♻️source-retention-laws/../../../../🧪️tests/🖥️test-app-mutations/../🖥️test-app-mutations-config/../../🧪️testing/🖥️test-app-mutations/🎚️config/🧬️mutations/📝️change-test-config/../../../../../🧪️tests/🎚️test-app-config-selection-unit/🦀️.rs:92:280
   |
92 | .....}=>panic!("funded config receiver close stayed pending")}.progress().fits(grant));
   |                                                                ^^^^^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: there is a method `on_progress` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/📡️replication/📡️wire/🥾️artifact-bootstrap/🦀️.rs:98:5
   |
98 |     fn on_progress(&mut self, progress: ArtifactBootstrapProgress);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the following traits which provide `progress` are implemented but not in scope; perhaps you want to import one of them
   |
 1 + use crate::store::ArtifactStoreInitializationAuthority;
   |
 1 + use crate::store::PackTransportPolicy;
   |
 1 + use crate::store::one_item_publication::ErasedMemberStoreOneItemPublication;
   |
 1 + use crate::store::semio_os_vcs::io::binary::semio_os_vcs_entity_identity::control::OriginalOperationReceiving;
   |
   = and 1 other candidate
```
