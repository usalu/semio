# 🩹 First Errors of `semio-os-store-ephemeral` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:44:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary -p semio-os-directory-access-policy -p semio-os-directory-tests-1 -p semio-os-directory-tests-2 -p semio-os-directory-browser-actor -p semio-os-directory-check-in -p semio-os-directory-schema -p semio-os-playbook-contract -p semio-framework-artifact-playbook-playbook -p semio-os-spr-cli -p semio-os-command -p semio-os-command-tests -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:30)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:30:112
   |
30 | ...acking(|| preparation.close_step(grant).result.unwrap());
   |                          ^^^^^^^^^^-------
   |                                    ||
   |                                    |expected `usize`, found `ArtifactStoreOneItemGrant`
   |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📤️ephemeral-one-item-publication/🦀️.rs:52:8
   |
52 |     fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::...
   |        ^^^^^^^^^^           -----       ------
help: provide the argument
   |
30 -         let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| preparation.close_step(grant).result.unwrap());
30 +         let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| preparation.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:30)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:30:130
   |
30 | ...ing::observe_backing(|| preparation.close_step(grant).result.unwrap());
   |                                                          ^^^^^^ unknown field
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:63)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:63:63
   |
63 |         let mut cleanup = ReturnedSnapshotReadRetirement::new(retained, retirement.clone());
   |                           ----------------------------------- ^^^^^^^^ expected `SharedOriginalStorage<String>`, found `Arc<String>`
   |                           |
   |                           arguments to this function are incorrect
   |
   = note: expected struct `SharedOriginalStorage<std::string::String>`
              found struct `SharedAllocation<std::string::String>`
note: associated function defined here
  --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📦️packages/🦀️rust/../../../🔗️arc-custody/🏭️factory/🦀️.rs:16:9
   |
16 |  pub fn new(alias:SharedOriginalStorage<T>,factory:Arc<dyn ArtifactOwnedValueRetirementFactory<T>>)->Self{Self{alias:ManuallyDrop::n...
   |         ^^^
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:66)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:66:112
    |
 66 | ...ve_backing(|| cleanup.close_step(grant).result.unwrap());
    |                          ^^^^^^^^^^-------
    |                                    ||
    |                                    |expected `usize`, found `RetainedCloneGrant`
    |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 66 -             let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| cleanup.close_step(grant).result.unwrap());
 66 +             let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| cleanup.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:66)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:66:130
   |
66 | ...testing::observe_backing(|| cleanup.close_step(grant).result.unwrap());
   |                                                          ^^^^^^ unknown field
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:138)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:138:34
    |
138 |         let denied = preparation.close_step(ArtifactStoreOneItemGrant { maximum_items: 0, ..physical_grant() }).result.unwrap();
    |                                  ^^^^^^^^^^--------------------------------------------------------------------
    |                                            ||
    |                                            |expected `usize`, found `ArtifactStoreOneItemGrant`
    |                                            argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📤️ephemeral-one-item-publication/🦀️.rs:52:8
    |
 52 |     fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value:...
    |        ^^^^^^^^^^           -----       ------
help: provide the argument
    |
138 -         let denied = preparation.close_step(ArtifactStoreOneItemGrant { maximum_items: 0, ..physical_grant() }).result.unwrap();
138 +         let denied = preparation.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap();
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:138)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📢️publication/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs:138:113
    |
138 |         let denied = preparation.close_step(ArtifactStoreOneItemGrant { maximum_items: 0, ..physical_grant() }).result.unwrap();
    |                                                                                                                 ^^^^^^ unknown field
```
