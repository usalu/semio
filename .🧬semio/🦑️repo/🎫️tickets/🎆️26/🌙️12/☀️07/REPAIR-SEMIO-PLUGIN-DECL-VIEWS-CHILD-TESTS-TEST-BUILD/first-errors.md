# 🩹 First Errors of `semio-plugin-decl-views-child-tests` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:27:42Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-original-job-ownership -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:14)

```text
error[E0599]: no associated function or constant named `admit_owned` found for struct `RetainedCloneSource<T, A>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:14:41
    |
 14 |  let(mut parent,_)=RetainedCloneSource::admit_owned(String::from("same actual original parent"),(),generous()).unwrap_or_else(|_|pa...
    |                                         ^^^^^^^^^^^ associated function or constant not found in `RetainedCloneSource<_, _>`
    |
help: there is an associated function `admission_owned` with a similar name
   --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:199:2
    |
199 |  pub fn admission_owned<B:RetireOwned>(owner:A,authority:B)->RetainedCloneSourceAdmission<A,A,B>{RetainedCloneSourceAdmission::new(...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:14)

```text
error[E0599]: no associated function or constant named `admit_owned` found for struct `RetainedCloneSource<T, A>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:14:211
    |
 14 | ...=RetainedCloneSource::admit_owned(String::from("same actual original parent"),(),generous()).unwrap_or_else(|_|panic!("other ret...
    |                          ^^^^^^^^^^^ associated function or constant not found in `RetainedCloneSource<_, _>`
    |
help: there is an associated function `admission_owned` with a similar name
   --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:199:2
    |
199 |  pub fn admission_owned<B:RetireOwned>(owner:A,authority:B)->RetainedCloneSourceAdmission<A,A,B>{RetainedCloneSourceAdmission::new(...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16:174
   |
16 | ...y_bytes).unwrap();close.step(exact(d)).unwrap();}assert!(close.terminal_is_empty());assert!(registry.terminal_is_empty());drop(pa...
   |                            ^^^^----------
   |                                ||
   |                                |expected `usize`, found `RetainedCloneGrant`
   |                                argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/🛬️lifted/👁️read/🦀️.rs:45:9
   |
45 |  pub fn step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
   |         ^^^^
help: provide the argument
   |
16 -  let mut close=ChildContentReadRetirement::new(view);for _ in 0..100000{if close.terminal_is_empty(){break}let d=close.demands(generous().maximum_copy_bytes).unwrap();close.step(exact(d)).unwrap();}assert!(close.terminal_is_empty());assert!(registry.terminal_is_empty());drop(payload);let mut registry_close=Some(semio_framework_value_snapshot_read::SnapshotReadRegistryAliasRetirement::new(registry));while registry_close.is_some(){semio_framework_value_snapshot_read::snapshot_registry_alias_close_step(&mut registry_close,generous()).unwrap();}for source in [&mut parent,&mut other_parent]{while !source.terminal_is_empty(){let d=source.next_close_demand(generous().maximum_copy_bytes).unwrap();source.close_step(exact(d)).unwrap();}}}
16 +  let mut close=ChildContentReadRetirement::new(view);for _ in 0..100000{if close.terminal_is_empty(){break}let d=close.demands(generous().maximum_copy_bytes).unwrap();close.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap();}assert!(close.terminal_is_empty());assert!(registry.terminal_is_empty());drop(payload);let mut registry_close=Some(semio_framework_value_snapshot_read::SnapshotReadRegistryAliasRetirement::new(registry));while registry_close.is_some(){semio_framework_value_snapshot_read::snapshot_registry_alias_close_step(&mut registry_close,generous()).unwrap();}for source in [&mut parent,&mut other_parent]{while !source.terminal_is_empty(){let d=source.next_close_demand(generous().maximum_copy_bytes).unwrap();source.close_step(exact(d)).unwrap();}}}
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16)

```text
error[E0277]: `semio_framework_value::RetirementPollExit` doesn't implement `std::fmt::Debug`
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16:189
     |
  16 | ...ep(exact(d)).unwrap();}assert!(close.terminal_is_empty());assert!(registry.terminal_is_empty());drop(payload);let mut registry_...
     |                 ^^^^^^ the trait `std::fmt::Debug` is not implemented for `semio_framework_value::RetirementPollExit`
     |
note: required by a bound in `Result::<T, E>::unwrap`
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/core/src/result.rs:1227:12
     |
1225 |     pub fn unwrap(self) -> T
     |            ------ required by a bound in this associated function
1226 |     where
1227 |         E: fmt::Debug,
     |            ^^^^^^^^^^ required by this bound in `Result::<T, E>::unwrap`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16:526
   |
16 | ....is_some(){semio_framework_value_snapshot_read::snapshot_registry_alias_close_step(&mut registry_close,generous()).unwrap();}for ...
   |               -----------------------------------------------------------------------                     ^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |               |
   |               arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/../../../../🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/🔒️registry/♻️retirement/🦀️.rs:61:8
   |
61 | pub fn snapshot_registry_alias_close_step(slot:&mut Option<SnapshotReadRegistryAliasRetirement>,effect:&mut RetainedAllocationEffect...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:16:538
   |
16 | ..._close,generous()).unwrap();}for source in [&mut parent,&mut other_parent]{while !source.terminal_is_empty(){let d=source.next_cl...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:21)

```text
error[E0599]: no associated function or constant named `admit_owned` found for struct `RetainedCloneSource<T, A>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:21:391
    |
 21 | ...=RetainedCloneSource::admit_owned(String::from("actual render parent"),(),generous()).unwrap_or_else(|_|panic!("original parent"...
    |                          ^^^^^^^^^^^ associated function or constant not found in `RetainedCloneSource<_, _>`
    |
help: there is an associated function `admission_owned` with a similar name
   --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:199:2
    |
199 |  pub fn admission_owned<B:RetireOwned>(owner:A,authority:B)->RetainedCloneSourceAdmission<A,A,B>{RetainedCloneSourceAdmission::new(...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:23)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🧪️tests/🥣️companion/🔎️lookup/../../../🎯️editor/📖️read/🧭️lookup/🧪️tests.rs:23:178
   |
23 | ...y_bytes).unwrap();close.step(exact(d)).unwrap();}assert!(close.terminal_is_empty());assert!(registry.terminal_is_empty());drop(pa...
   |                            ^^^^----------
   |                                ||
   |                                |expected `usize`, found `RetainedCloneGrant`
   |                                argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/🛬️lifted/👁️read/🦀️.rs:45:9
   |
45 |  pub fn step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
   |         ^^^^
help: provide the argument
   |
23 -  let mut close=ChildContentReadRetirement::new(children);for _ in 0..100000{if close.terminal_is_empty(){break}let d=close.demands(generous().maximum_copy_bytes).unwrap();close.step(exact(d)).unwrap();}assert!(close.terminal_is_empty());assert!(registry.terminal_is_empty());drop(payload);let mut alias=Some(semio_framework_value_snapshot_read::SnapshotReadRegistryAliasRetirement::new(registry));while alias.is_some(){semio_framework_value_snapshot_read::snapshot_registry_alias_close_step(&mut alias,generous()).unwrap();}while !parent.terminal_is_empty(){let d=parent.next_close_demand(generous().maximum_copy_bytes).unwrap();parent.close_step(exact(d)).unwrap();}
23 +  let mut close=ChildContentReadRetirement::new(children);for _ in 0..100000{if close.terminal_is_empty(){break}let d=close.demands(generous().maximum_copy_bytes).unwrap();close.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap();}assert!(close.terminal_is_empty());assert!(registry.terminal_is_empty());drop(payload);let mut alias=Some(semio_framework_value_snapshot_read::SnapshotReadRegistryAliasRetirement::new(registry));while alias.is_some(){semio_framework_value_snapshot_read::snapshot_registry_alias_close_step(&mut alias,generous()).unwrap();}while !parent.terminal_is_empty(){let d=parent.next_close_demand(generous().maximum_copy_bytes).unwrap();parent.close_step(exact(d)).unwrap();}
   |
```
