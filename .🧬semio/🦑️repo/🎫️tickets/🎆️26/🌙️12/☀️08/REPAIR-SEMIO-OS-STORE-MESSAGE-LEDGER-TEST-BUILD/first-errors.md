# 🩹 First Errors of `semio-os-store-message-ledger` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:21:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-engine -p semio-os-store-engine-derived -p semio-os-store-engine-stage -p semio-os-store-engine-close -p semio-os-store-engine-core -p semio-os-store-engine-bundle -p semio-os-store-envelope -p semio-os-store-config -p semio-os-store-projection -p semio-os-store-one-item -p semio-os-store-one-item-publication -p semio-os-store-initialization-runtime -p semio-os-store-engine-owners -p semio-os-store-initialization-replay -p semio-os-store-presence -p semio-os-presence-native-snapshot -p semio-os-store-mutation-report -p semio-os-store-ledger -p semio-os-store-message-ledger -p semio-os-store-space -p semio-os-store-space-history -p semio-os-store-codec-factory -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:24)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:24:112
    |
 24 | ...rve_backing(|| owner.close_step(denied).result);
    |                         ^^^^^^^^^^--------
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 24 -             let (result, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.close_step(denied).result);
 24 +             let (result, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result);
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:24)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:24:131
   |
24 | ..._testing::observe_backing(|| owner.close_step(denied).result);
   |                                                          ^^^^^^ unknown field
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28:106
    |
 28 | ...erve_backing(|| owner.close_step(paid).result.unwrap());
    |                          ^^^^^^^^^^------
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
 28 -         let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.close_step(paid).result.unwrap());
 28 +         let (step, allocated, released) = semio_framework_trace_memory_testing::observe_backing(|| owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28:123
   |
28 | ...ry_testing::observe_backing(|| owner.close_step(paid).result.unwrap());
   |                                                          ^^^^^^ unknown field
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:58)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:58:46
    |
 58 |     while !owner.terminal_is_empty() { owner.close_step(grant).result.unwrap(); }
    |                                              ^^^^^^^^^^-------
    |                                                        ||
    |                                                        |expected `usize`, found `RetainedCloneGrant`
    |                                                        argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 58 -     while !owner.terminal_is_empty() { owner.close_step(grant).result.unwrap(); }
 58 +     while !owner.terminal_is_empty() { owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap(); }
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:58)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:58:64
   |
58 |     while !owner.terminal_is_empty() { owner.close_step(grant).result.unwrap(); }
   |                                                                ^^^^^^ unknown field
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:86)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:86:92
   |
86 | ...esting::observe_backing(|| semio_framework_value::close_factory_ticket(&mut output, paid).result.unwrap());
   |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------
   |                                                                          |             |
   |                                                                          |             expected `usize`, found `RetainedCloneGrant`
   |                                                                          argument #3 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../../🎟️tickets/🦀️.rs:13:8
   |
13 | pub fn close_factory_ticket<T:ErasedSnapshotRetirement+?Sized>(slot:&mut Option<Box<T>>,body:usize,effect:&mut crate::RetainedAlloca...
   |        ^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
86 -         let (step, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| semio_framework_value::close_factory_ticket(&mut output, paid).result.unwrap());
86 +         let (step, born, freed) = semio_framework_trace_memory_testing::observe_backing(|| semio_framework_value::close_factory_ticket(&mut output, /* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:86)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📨️messages/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:86:155
   |
86 | ...mework_value::close_factory_ticket(&mut output, paid).result.unwrap());
   |                                                          ^^^^^^ unknown field
```
