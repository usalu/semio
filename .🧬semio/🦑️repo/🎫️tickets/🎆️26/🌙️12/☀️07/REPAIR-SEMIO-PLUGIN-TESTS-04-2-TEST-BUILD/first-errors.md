# 🩹 First Errors of `semio-plugin-tests-04-2` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:02:07Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:6)

```text
error: #[serde(rename_all)] is `camelCase` but #[value(rename_all)] is absent; the first-party decoder reads only #[value(...)], declare the same on both
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:6:1
  |
6 | #[canonical_json(owner = semio_framework_pack_json)]
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:6)

```text
error: #[serde(rename_all)] is `camelCase` but #[value(rename_all)] is absent; the first-party decoder reads only #[value(...)], declare the same on both
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:6:1
  |
6 | #[canonical_json(owner = semio_framework_pack_json)]
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:43)

```text
error[E0277]: the trait bound `set_transaction_count::SetTransactionCount: FromValue` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:43:49
    |
 43 | impl MutationKind<TxnSnapshot, TxnMutation> for SetTransactionCount {
    |                                                 ^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `FromValue` is not implemented for `set_transaction_count::SetTransactionCount`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:9:1
    |
  9 | pub(crate) struct SetTransactionCount {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `FromValue`:
              ()
              (A, B)
              (A, B, C)
              AbsoluteLayout
              AccessibilitySpec
              ActionAddress
              ActionArgControl
              ActionArgDef
            and 993 others
note: required by a bound in `MutationKind`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust/../../🦀️.rs:235:74
    |
235 | pub trait MutationKind<P, Op>: MutationLeaf + protocol::value::ToValue + protocol::value::FromValue
    |                                                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `MutationKind`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p84d36/debug/build/semio-plugin-tests-04-2/411a7c1203ddb9dd/out/semio_plugin_tests_04_2-411a7c1203ddb9dd.long-type-17101892473836601074.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:43)

```text
error[E0277]: the trait bound `set_transaction_count::SetTransactionCount: ToValue` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:43:49
    |
 43 | impl MutationKind<TxnSnapshot, TxnMutation> for SetTransactionCount {
    |                                                 ^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `ToValue` is not implemented for `set_transaction_count::SetTransactionCount`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:9:1
    |
  9 | pub(crate) struct SetTransactionCount {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `ToValue`:
              &str
              ()
              (A, B)
              (A, B, C)
              AbsoluteLayout
              AccessibilitySpec
              ActionAddress
              ActionArgControl
            and 1008 others
note: required by a bound in `MutationKind`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust/../../🦀️.rs:235:47
    |
235 | pub trait MutationKind<P, Op>: MutationLeaf + protocol::value::ToValue + protocol::value::FromValue
    |                                               ^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `MutationKind`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p84d36/debug/build/semio-plugin-tests-04-2/411a7c1203ddb9dd/out/semio_plugin_tests_04_2-411a7c1203ddb9dd.long-type-17101892473836601074.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:52)

```text
error[E0277]: the trait bound `set_transaction_count::SetTransactionCount: FromValue` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:52:71
    |
 52 | impl semio_os_command::ColdMutationKind<TxnSnapshot, TxnMutation> for SetTransactionCount {
    |                                                                       ^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `FromValue` is not implemented for `set_transaction_count::SetTransactionCount`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:9:1
    |
  9 | pub(crate) struct SetTransactionCount {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `FromValue`:
              ()
              (A, B)
              (A, B, C)
              AbsoluteLayout
              AccessibilitySpec
              ActionAddress
              ActionArgControl
              ActionArgDef
            and 993 others
note: required by a bound in `ColdMutationKind`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust/../../🦀️.rs:266:72
    |
266 | pub trait ColdMutationKind<P,Op>:MutationLeaf+protocol::value::ToValue+protocol::value::FromValue where Op:protocol::ColdMutation<P>{
    |                                                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ColdMutationKind`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p84d36/debug/build/semio-plugin-tests-04-2/411a7c1203ddb9dd/out/semio_plugin_tests_04_2-411a7c1203ddb9dd.long-type-17101892473836601074.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:52)

```text
error[E0277]: the trait bound `set_transaction_count::SetTransactionCount: ToValue` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:52:71
    |
 52 | impl semio_os_command::ColdMutationKind<TxnSnapshot, TxnMutation> for SetTransactionCount {
    |                                                                       ^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `ToValue` is not implemented for `set_transaction_count::SetTransactionCount`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📝️set-transaction/🦀️.rs:9:1
    |
  9 | pub(crate) struct SetTransactionCount {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `ToValue`:
              &str
              ()
              (A, B)
              (A, B, C)
              AbsoluteLayout
              AccessibilitySpec
              ActionAddress
              ActionArgControl
            and 1008 others
note: required by a bound in `ColdMutationKind`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust/../../🦀️.rs:266:47
    |
266 | pub trait ColdMutationKind<P,Op>:MutationLeaf+protocol::value::ToValue+protocol::value::FromValue where Op:protocol::ColdMutation<P>{
    |                                               ^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ColdMutationKind`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p84d36/debug/build/semio-plugin-tests-04-2/411a7c1203ddb9dd/out/semio_plugin_tests_04_2-411a7c1203ddb9dd.long-type-17101892473836601074.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:43)

```text
error[E0277]: the trait bound `set_transaction_count_and_notify::SetTransactionCountAndNotify: FromValue` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:43:49
    |
 43 | impl MutationKind<TxnSnapshot, TxnMutation> for SetTransactionCountAndNotify {
    |                                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `FromValue` is not implemented for `set_transaction_count_and_notify::SetTransactionCountAndNotify`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:9:1
    |
  9 | pub(crate) struct SetTransactionCountAndNotify {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `FromValue`:
              ()
              (A, B)
              (A, B, C)
              AbsoluteLayout
              AccessibilitySpec
              ActionAddress
              ActionArgControl
              ActionArgDef
            and 993 others
note: required by a bound in `MutationKind`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust/../../🦀️.rs:235:74
    |
235 | pub trait MutationKind<P, Op>: MutationLeaf + protocol::value::ToValue + protocol::value::FromValue
    |                                                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `MutationKind`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p84d36/debug/build/semio-plugin-tests-04-2/411a7c1203ddb9dd/out/semio_plugin_tests_04_2-411a7c1203ddb9dd.long-type-17101892473836601074.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:43)

```text
error[E0277]: the trait bound `set_transaction_count_and_notify::SetTransactionCountAndNotify: ToValue` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:43:49
    |
 43 | impl MutationKind<TxnSnapshot, TxnMutation> for SetTransactionCountAndNotify {
    |                                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `ToValue` is not implemented for `set_transaction_count_and_notify::SetTransactionCountAndNotify`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/../../🧪️testing/🧬️mutation-fixtures/🔀️transaction/🧬️mutations/📣️set-transaction/🦀️.rs:9:1
    |
  9 | pub(crate) struct SetTransactionCountAndNotify {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `ToValue`:
              &str
              ()
              (A, B)
              (A, B, C)
              AbsoluteLayout
              AccessibilitySpec
              ActionAddress
              ActionArgControl
            and 1008 others
note: required by a bound in `MutationKind`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust/../../🦀️.rs:235:47
    |
235 | pub trait MutationKind<P, Op>: MutationLeaf + protocol::value::ToValue + protocol::value::FromValue
    |                                               ^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `MutationKind`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p84d36/debug/build/semio-plugin-tests-04-2/411a7c1203ddb9dd/out/semio_plugin_tests_04_2-411a7c1203ddb9dd.long-type-17101892473836601074.txt'
    = note: consider using `--verbose` to print the full type name to the console
```
