# 🩹 First Errors of `semio-framework-artifact-playbook-playbook` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:44:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary -p semio-os-directory-access-policy -p semio-os-directory-tests-1 -p semio-os-directory-tests-2 -p semio-os-directory-browser-actor -p semio-os-directory-check-in -p semio-os-directory-schema -p semio-os-playbook-contract -p semio-framework-artifact-playbook-playbook -p semio-os-spr-cli -p semio-os-command -p semio-os-command-tests -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:8)

```text
error[E0425]: cannot find type `RetainedCloneGrant` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:8:66
  |
8 | fn quoted_grant(owner:&GenerationRootRetirement,baseline:usize)->RetainedCloneGrant{let copy=baseline.max(owner.next_copy_byte_demand...
  |                                                                  ^^^^^^^^^^^^^^^^^^ not found in this scope
  |
help: consider importing one of these structs
  |
2 + use crate::dsl::RetainedCloneGrant;
  |
2 + use semio_framework::RetainedCloneGrant;
  |
2 + use semio_framework_value::RetainedCloneGrant;
  |
2 + use semio_framework_value_native_owned::RetainedCloneGrant;
  |
  = and 3 other candidates
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:8)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:8:147
  |
8 | ...max(owner.next_copy_byte_demand().unwrap());RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owne...
  |                                                ^^^^^^^^^^^^^^^^^^ not found in this scope
  |
help: consider importing one of these structs
  |
2 + use crate::dsl::RetainedCloneGrant;
  |
2 + use semio_framework::RetainedCloneGrant;
  |
2 + use semio_framework_value::RetainedCloneGrant;
  |
2 + use semio_framework_value_native_owned::RetainedCloneGrant;
  |
  = and 3 other candidates
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:13)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:13:45
   |
13 |   let(step,heap)=observe(||owner.close_step(RetainedCloneGrant{maximum_items:0,..grant}).unwrap());assert_eq!(step.progress(),Defaul...
   |                                             ^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 2 + use crate::dsl::RetainedCloneGrant;
   |
 2 + use semio_framework::RetainedCloneGrant;
   |
 2 + use semio_framework_value::RetainedCloneGrant;
   |
 2 + use semio_framework_value_native_owned::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:14)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:14:101
   |
14 | ...et(result,heap)=observe(||owner.close_step(RetainedCloneGrant{maximum_depth:depth,..grant}));assert_eq!(result.unwrap_err().kind,...
   |                                               ^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 2 + use crate::dsl::RetainedCloneGrant;
   |
 2 + use semio_framework::RetainedCloneGrant;
   |
 2 + use semio_framework_value::RetainedCloneGrant;
   |
 2 + use semio_framework_value_native_owned::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:15)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:15:68
   |
15 |   for under in [grant.maximum_capacity_bytes.checked_sub(1).map(|n|RetainedCloneGrant{maximum_capacity_bytes:n,..grant}),grant.maxim...
   |                                                                    ^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 2 + use crate::dsl::RetainedCloneGrant;
   |
 2 + use semio_framework::RetainedCloneGrant;
   |
 2 + use semio_framework_value::RetainedCloneGrant;
   |
 2 + use semio_framework_value_native_owned::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:15)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:15:172
   |
15 | ...aximum_release_bytes.checked_sub(1).map(|n|RetainedCloneGrant{maximum_release_bytes:n,..grant})].into_iter().flatten(){let(step,h...
   |                                               ^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 2 + use crate::dsl::RetainedCloneGrant;
   |
 2 + use semio_framework::RetainedCloneGrant;
   |
 2 + use semio_framework_value::RetainedCloneGrant;
   |
 2 + use semio_framework_value_native_owned::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:16)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:16:85
   |
16 |   if let Some(copy)=owner.next_copy_byte_demand().unwrap().checked_sub(1){let under=RetainedCloneGrant{maximum_copy_bytes:copy,maxim...
   |                                                                                     ^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 2 + use crate::dsl::RetainedCloneGrant;
   |
 2 + use semio_framework::RetainedCloneGrant;
   |
 2 + use semio_framework_value::RetainedCloneGrant;
   |
 2 + use semio_framework_value_native_owned::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:20)

```text
error[E0433]: cannot find type `RetainedCloneStep` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook/📦️packages/🦀️rust/../../🧬️generation/🧪️tests/🧬️generation/🦀️.rs:20:177
   |
20 | ...).unwrap());assert!(matches!(step,RetainedCloneStep::Complete(_)));assert_eq!(step.progress(),Default::default());assert_eq!(heap...
   |                                      ^^^^^^^^^^^^^^^^^ use of undeclared type `RetainedCloneStep`
   |
help: consider importing one of these enums
   |
 2 + use crate::dsl::RetainedCloneStep;
   |
 2 + use semio_framework_value::RetainedCloneStep;
   |
 2 + use semio_framework_value_native_owned::RetainedCloneStep;
   |
 2 + use semio_framework_value_ordered::RetainedCloneStep;
   |
   = and 2 other candidates
```
