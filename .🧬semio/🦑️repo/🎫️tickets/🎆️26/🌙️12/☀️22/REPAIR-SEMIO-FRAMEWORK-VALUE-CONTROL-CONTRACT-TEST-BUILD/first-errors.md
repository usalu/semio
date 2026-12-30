# 🩹 First Errors of `semio-framework-value-control-contract` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:02:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-retirement-owner -p semio-framework-value-retirement -p semio-framework-value-shared-issuance -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement-contract -p semio-framework-value-failure-tests -p semio-framework-value-retirement-recipient -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-derive-resources -p semio-framework-value-intrinsic -p semio-framework-value-equality -p semio-framework-value-control-reply -p semio-framework-value-source-turn -p semio-framework-value-control-physical -p semio-framework-value-control-contract -p semio-framework-value-resident -p semio-framework-value-paged-list -p semio-framework-value-retained-work -p semio-framework-value-persistent -p semio-framework-value-edit -p semio-framework-value-native-slice-equality -p semio-framework-value-registry -p semio-framework-value-shared-utf8`

## Error 1 (🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76)

```text
error[E0599]: no method named `abandon` found for mutable reference `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>` in the current scope
  --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76:8
   |
76 |   loan.abandon(&mut fresh);loan.abandon(&mut granted);loan.abandon(&mut accepted);loan.abandon(&mut pending);
   |        ^^^^^^^ method not found in `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>`
```

## Error 2 (🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76)

```text
error[E0599]: no method named `abandon` found for mutable reference `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>` in the current scope
  --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76:33
   |
76 |   loan.abandon(&mut fresh);loan.abandon(&mut granted);loan.abandon(&mut accepted);loan.abandon(&mut pending);
   |                                 ^^^^^^^ method not found in `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>`
```

## Error 3 (🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76)

```text
error[E0599]: no method named `abandon` found for mutable reference `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>` in the current scope
  --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76:60
   |
76 |   loan.abandon(&mut fresh);loan.abandon(&mut granted);loan.abandon(&mut accepted);loan.abandon(&mut pending);
   |                                                            ^^^^^^^ method not found in `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>`
```

## Error 4 (🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76)

```text
error[E0599]: no method named `abandon` found for mutable reference `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>` in the current scope
  --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:76:88
   |
76 |   loan.abandon(&mut fresh);loan.abandon(&mut granted);loan.abandon(&mut accepted);loan.abandon(&mut pending);
   |                                                                                        ^^^^^^^ method not found in `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>`
```

## Error 5 (🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:78)

```text
error[E0599]: no method named `abandon_completion` found for mutable reference `&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>` in the current scope
   --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🧪️tests/payouts.rs:78:32
    |
 78 |   let mut completion=None;loan.abandon_completion(&mut completion);assert!(completion.is_none());
    |                                ^^^^^^^^^^^^^^^^^^
    |
help: there is a method `stage_completion` with a similar name, but with different arguments
   --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🦀️.rs:163:2
    |
163 |  pub fn stage_completion(&self,slot:&mut Opti...me<Option<RetainedCloneProgress>,ValueError>{us...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
