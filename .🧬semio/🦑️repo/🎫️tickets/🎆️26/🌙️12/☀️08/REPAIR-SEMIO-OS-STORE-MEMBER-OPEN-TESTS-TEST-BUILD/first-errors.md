# 🩹 First Errors of `semio-os-store-member-open-tests` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../🔬️unit/../../../🏭️operation/📦️catalog/🦀️.rs:32)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../🔬️unit/../../../🏭️operation/📦️catalog/🦀️.rs:32:145
    |
 32 | ...| owners.close_uninstalled_owners_step(denied).unwrap());
    |             ----------------------------- ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |             |
    |             arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏠️owners/📦️packages/🦀️rust/../../🦀️.rs:543:12
    |
543 |     pub fn close_uninstalled_owners_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Ret...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../🔬️unit/../../../🏭️operation/📦️catalog/🦀️.rs:37)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../🔬️unit/../../../🏭️operation/📦️catalog/🦀️.rs:37:141
    |
 37 | ...|| owners.close_uninstalled_owners_step(grant).unwrap());
    |              ----------------------------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |              |
    |              arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏠️owners/📦️packages/🦀️rust/../../🦀️.rs:543:12
    |
543 |     pub fn close_uninstalled_owners_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Ret...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🏭️factory/🧪️tests/🏭️factory/🦀️.rs:227)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🏭️factory/🧪️tests/🏭️factory/🦀️.rs:227:22
    |
227 | ..._eq!(owner.close_step(RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: grant, ..Default::default() }).result.unwrap(),...
    |               ^^^^^^^^^^------------------------------------------------------------------------------------------
    |                         ||
    |                         |expected `usize`, found `RetainedCloneGrant`
    |                         argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
227 -     assert_eq!(owner.close_step(RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: grant, ..Default::default() }).result.unwrap(), RetainedCloneStep::Progress(Default::default()));
227 +     assert_eq!(owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap(), RetainedCloneStep::Progress(Default::default()));
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🏭️factory/🧪️tests/🏭️factory/🦀️.rs:227)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🏭️factory/🧪️tests/🏭️factory/🦀️.rs:227:123
    |
227 | ...0, maximum_copy_bytes: grant, ..Default::default() }).result.unwrap(), RetainedCloneStep::Progress(Default::default()));
    |                                                          ^^^^^^ unknown field
    |
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pb4613/debug/build/semio-os-store-member-open-tests/bab151cb5f788993/out/semio_os_store_member_open_tests-bab151cb5f788993.long-type-16867421013084607554.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🗂️dictionary/🧪️tests/🗂️dictionary/🦀️.rs:187)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🗂️dictionary/🧪️tests/🗂️dictionary/🦀️.rs:187:22
    |
187 | ...(owner.close_step(RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: payload_grant, ..Default::default() }).result.unwra...
    |           ^^^^^^^^^^--------------------------------------------------------------------------------------------------
    |                     ||
    |                     |expected `usize`, found `RetainedCloneGrant`
    |                     argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
187 -     assert_eq!(owner.close_step(RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: payload_grant, ..Default::default() }).result.unwrap(), RetainedCloneStep::Progress(Default::default()));
187 +     assert_eq!(owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap(), RetainedCloneStep::Progress(Default::default()));
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🗂️dictionary/🧪️tests/🗂️dictionary/🦀️.rs:187)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🗂️dictionary/🧪️tests/🗂️dictionary/🦀️.rs:187:131
    |
187 | ...um_copy_bytes: payload_grant, ..Default::default() }).result.unwrap(), RetainedCloneStep::Progress(Default::default()));
    |                                                          ^^^^^^ unknown field
    |
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pb4613/debug/build/semio-os-store-member-open-tests/bab151cb5f788993/out/semio_os_store_member_open_tests-bab151cb5f788993.long-type-16867421013084607554.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🧪️tests/🔬️unit/🦀️.rs:61)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🧪️tests/🔬️unit/🦀️.rs:61:102
    |
 61 | ..._this_thread(|| owner.close_step(grant).result.unwrap());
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
 61 -         let (step, events) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| owner.close_step(grant).result.unwrap());
 61 +         let (step, events) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🧪️tests/🔬️unit/🦀️.rs:61)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🧪️tests/🍰️companion/📦️packages/🦀️rust/../../../../📜️history/🧪️tests/🔬️unit/🦀️.rs:61:120
   |
61 | ...allocations_on_this_thread(|| owner.close_step(grant).result.unwrap());
   |                                                          ^^^^^^ unknown field
   |
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pb4613/debug/build/semio-os-store-member-open-tests/bab151cb5f788993/out/semio_os_store_member_open_tests-bab151cb5f788993.long-type-16867421013084607554.txt'
   = note: consider using `--verbose` to print the full type name to the console
```
