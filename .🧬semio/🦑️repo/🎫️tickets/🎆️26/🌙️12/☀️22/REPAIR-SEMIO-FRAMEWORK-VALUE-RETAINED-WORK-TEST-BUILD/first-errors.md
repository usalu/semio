# 🩹 First Errors of `semio-framework-value-retained-work` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:02:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-retirement-owner -p semio-framework-value-retirement -p semio-framework-value-shared-issuance -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement-contract -p semio-framework-value-failure-tests -p semio-framework-value-retirement-recipient -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-derive-resources -p semio-framework-value-intrinsic -p semio-framework-value-equality -p semio-framework-value-control-reply -p semio-framework-value-source-turn -p semio-framework-value-control-physical -p semio-framework-value-control-contract -p semio-framework-value-resident -p semio-framework-value-paged-list -p semio-framework-value-retained-work -p semio-framework-value-persistent -p semio-framework-value-edit -p semio-framework-value-native-slice-equality -p semio-framework-value-registry -p semio-framework-value-shared-utf8`

## Error 1 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:3)

```text
error[E0433]: cannot find `effect` in `crate`
 --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:3:444
  |
3 | ...e_byte_demand().unwrap();let step=crate::effect::settle(RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_cap...
  |                                             ^^^^^^ could not find `effect` in the crate root
```

## Error 2 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:3)

```text
error[E0433]: cannot find module or crate `wallet` in this scope
 --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:3:714
  |
3 | ...emand().unwrap()},&mut None,|effect|wallet::poll(effect,|effect,reply|owner.step_into(effect.grant().maximum_copy_bytes,effect,rep...
  |                                        ^^^^^^ use of unresolved module or unlinked crate `wallet`
  |
  = help: if you wanted to use a crate named `wallet`, use `cargo add wallet` to add it to your `Cargo.toml`
```

## Error 3 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:5)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:5:974
   |
 5 | ...);let ready=work.slot(&mut values,&mut None).unwrap();(ready,work.receipt())});assert!(!ready);assert_eq!(receipt.retained_capaci...
   |                     ----             ^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `&mut Option<_>`
   |                     |
   |                     arguments to this method are incorrect
   |
   = note: expected mutable reference `&mut RetainedAllocationEffect<'_>`
              found mutable reference `&mut Option<_>`
note: method defined here
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🦀️.rs:27:9
   |
27 | ...fn slot<T>(&mut self,values:&mut PagedList<T,{usize::MAX}>,effect:&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->...
   |       ^^^^                                                    --------------------------------------------------------------------------------
```

## Error 4 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:5)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:5:1370
   |
 5 | ...);let ready=work.slot(&mut values,&mut None).unwrap();if ready{work.push(&mut values,value).unwrap();}(ready,work.receipt())});as...
   |                     ----             ^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `&mut Option<_>`
   |                     |
   |                     arguments to this method are incorrect
   |
   = note: expected mutable reference `&mut RetainedAllocationEffect<'_>`
              found mutable reference `&mut Option<_>`
note: method defined here
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🦀️.rs:27:9
   |
27 | ...fn slot<T>(&mut self,values:&mut PagedList<T,{usize::MAX}>,effect:&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->...
   |       ^^^^                                                    --------------------------------------------------------------------------------
```

## Error 5 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6:385
   |
 6 | ...nd));assert!(!work.slot(values,&mut None).unwrap());}}let mut partial=RetainedWorkLedger::new(RetainedCloneGrant{maximum_items:1,...
   |                       ----        ^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `&mut Option<_>`
   |                       |
   |                       arguments to this method are incorrect
   |
   = note: expected mutable reference `&mut RetainedAllocationEffect<'_>`
              found mutable reference `&mut Option<_>`
note: method defined here
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🦀️.rs:27:9
   |
27 | ...fn slot<T>(&mut self,values:&mut PagedList<T,{usize::MAX}>,effect:&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->...
   |       ^^^^                                                    --------------------------------------------------------------------------------
```

## Error 6 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6:603
   |
 6 | ...;assert!(partial.slot(&mut first,&mut None).unwrap());assert!(!partial.slot(&mut second,&mut None).unwrap());assert_eq!(partial.r...
   |                     ----            ^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `&mut Option<_>`
   |                     |
   |                     arguments to this method are incorrect
   |
   = note: expected mutable reference `&mut RetainedAllocationEffect<'_>`
              found mutable reference `&mut Option<_>`
note: method defined here
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🦀️.rs:27:9
   |
27 | ...fn slot<T>(&mut self,values:&mut PagedList<T,{usize::MAX}>,effect:&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->...
   |       ^^^^                                                    --------------------------------------------------------------------------------
```

## Error 7 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6:658
   |
 6 | ...assert!(!partial.slot(&mut second,&mut None).unwrap());assert_eq!(partial.receipt().copied_bytes,0);assert_eq!(partial.next_deman...
   |                     ----             ^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `&mut Option<_>`
   |                     |
   |                     arguments to this method are incorrect
   |
   = note: expected mutable reference `&mut RetainedAllocationEffect<'_>`
              found mutable reference `&mut Option<_>`
note: method defined here
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🦀️.rs:27:9
   |
27 | ...fn slot<T>(&mut self,values:&mut PagedList<T,{usize::MAX}>,effect:&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->...
   |       ^^^^                                                    --------------------------------------------------------------------------------
```

## Error 8 (🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:6:962
   |
 6 | ...1});assert!(both.slot(&mut first,&mut None).unwrap());assert!(both.slot(&mut second,&mut None).unwrap());both.push(&mut first,5)....
   |                     ----            ^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `&mut Option<_>`
   |                     |
   |                     arguments to this method are incorrect
   |
   = note: expected mutable reference `&mut RetainedAllocationEffect<'_>`
              found mutable reference `&mut Option<_>`
note: method defined here
  --> 🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📦️packages/🦀️rust/../../🦀️.rs:27:9
   |
27 | ...fn slot<T>(&mut self,values:&mut PagedList<T,{usize::MAX}>,effect:&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->...
   |       ^^^^                                                    --------------------------------------------------------------------------------
```
