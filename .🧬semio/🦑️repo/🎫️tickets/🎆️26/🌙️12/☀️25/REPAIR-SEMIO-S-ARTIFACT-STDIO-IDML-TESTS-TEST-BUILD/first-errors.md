# 🩹 First Errors of `semio-s-artifact-stdio-idml-tests` (tests)

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.toml`, revision `tree-20261225T0000`, checked on g1-m01 at 2026-12-25T07:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.toml --jobs 4 -p semio-s-artifact-stdio-idml-any -p semio-s-artifact-stdio-idml-story -p semio-s-artifact-stdio-idml -p semio-s-artifact-stdio-idml-tests -p semio-s-artifact-stdio-idml-schema`

## Error 1 (🧪️tests/../🚪️io/🧪️tests/🦀️.rs:2)

```text
error[E0432]: unresolved import `semio_framework_artifact_reference`
 --> 🧪️tests/../🚪️io/🧪️tests/🦀️.rs:2:5
  |
2 | use semio_framework_artifact_reference::{ArtifactDialect, Dialect};
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_artifact_reference`
  |
  = help: if you wanted to use a crate named `semio_framework_artifact_reference`, use `cargo add semio_framework_artifact_reference` to add it to your `Cargo.toml`
```

## Error 2 (🧪️tests/native.rs:34)

```text
error[E0308]: mismatched types
  --> 🧪️tests/native.rs:34:115
   |
34 | ...sages().iter().any(|message| message.code == "mutation.invariant"), "{name}: rejection diagnostic"); }
   |                                 ------------    ^^^^^^^^^^^^^^^^^^^^ expected `FaultCode`, found `&str`
   |                                 |
   |                                 expected because this is `FaultCode`
   |
help: call `Into::into` on this expression to convert `&'static str` into `FaultCode`
   |
34 |         if !case["accepted"].as_bool().unwrap() { assert!(outcome.messages().iter().any(|message| message.code == "mutation.invariant".into()), "{name}: rejection diagnostic"); }
   |                                                                                                                                       +++++++
```

## Error 3 (🧪️tests/native.rs:110)

```text
error[E0599]: no method named `validate_stdio` found for struct `semio_plugin_identity::ArtifactDefinition` in the current scope
   --> 🧪️tests/native.rs:110:16
    |
110 |     definition.validate_stdio().unwrap();
    |                ^^^^^^^^^^^^^^
    |
   --> ✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🏗️assembly/../🪜️definition-hierarchy/🦀️.rs:114:7
    |
    = note: the method is available for `semio_plugin_identity::ArtifactDefinition` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `StdioArtifactDefinition` which provides `validate_stdio` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_s_artifact_stdio_contract::definition_hierarchy::StdioArtifactDefinition;
    |
help: there is a method `validate` with a similar name
    |
110 -     definition.validate_stdio().unwrap();
110 +     definition.validate().unwrap();
    |
```

## Error 4 (🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:7)

```text
error[E0599]: no associated function or constant named `admit_owned` found for struct `RetainedCloneSource<T, A>` in the current scope
 --> 🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:7:242
  |
7 | ...h RetainedCloneSource::admit_owned(value,(),g){Ok((source,_))=>source,Err((error,_,_))=>panic!("{error}")}}
  |                           ^^^^^^^^^^^ associated function or constant not found in `RetainedCloneSource<_, _>`
  |
help: there is an associated function `admission_owned` with a similar name
 --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:199:1
```

## Error 5 (🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:8)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
 --> 🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:8:406
  |
8 | ...d().unwrap()};source.close_step(grant(d)).unwrap();}panic!("original field source close stalled");}
  |                         ^^^^^^^^^^----------
  |                                   ||
  |                                   |expected `usize`, found `RetainedCloneGrant`
  |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
  |
note: method defined here
 --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:105:8
help: provide the argument
  |
8 - fn close_source<T:RetireOwned+Sync+'static>(source:&mut RetainedCloneSource<T>){for _ in 0..100000{if source.terminal_is_empty(){return;}let d=RetirementDemand{copy_bytes:source.next_close_copy_byte_demand().unwrap(),capacity_bytes:source.next_close_capacity_byte_demand(4096).unwrap(),release_bytes:source.next_close_release_byte_demand().unwrap(),depth:source.next_close_depth_demand().unwrap()};source.close_step(grant(d)).unwrap();}panic!("original field source close stalled");}
8 + fn close_source<T:RetireOwned+Sync+'static>(source:&mut RetainedCloneSource<T>){for _ in 0..100000{if source.terminal_is_empty(){return;}let d=RetirementDemand{copy_bytes:source.next_close_copy_byte_demand().unwrap(),capacity_bytes:source.next_close_capacity_byte_demand(4096).unwrap(),release_bytes:source.next_close_release_byte_demand().unwrap(),depth:source.next_close_depth_demand().unwrap()};source.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap();}panic!("original field source close stalled");}
  |
```

## Error 6 (🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:8)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
 --> 🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:8:427
  |
8 | ...ose_step(grant(d)).unwrap();}panic!("original field source close stalled");}
  |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 7 (🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:9)

```text
error[E0061]: this method takes 5 arguments but 1 argument was supplied
 --> 🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:9:199
  |
9 | ... in underfunded(d){assert_eq!(owner.close_step(g).unwrap().progress(),Default::default());}owner.close_step(grant(d)).unwrap();}pa...
  |                                        ^^^^^^^^^^---
  |                                                  ||
  |                                                  |expected `usize`, found `RetainedCloneGrant`
  |                                                  multiple arguments are missing
  |
note: method defined here
 --> .semio-offload/p/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🚪️io/🛂️admission/🔢️version/🧳️retained/🦀️.rs:60:11
help: provide the arguments
  |
9 - fn close(owner:&mut RetainedIdmlVersion){owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){return;}let d=owner.close_demand(4096).unwrap();for g in underfunded(d){assert_eq!(owner.close_step(g).unwrap().progress(),Default::default());}owner.close_step(grant(d)).unwrap();}panic!("partial IDML version close stalled");}
9 + fn close(owner:&mut RetainedIdmlVersion){owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){return;}let d=owner.close_demand(4096).unwrap();for g in underfunded(d){assert_eq!(owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */, /* &mut Flight */, /* bool */, /* &mut u128 */).unwrap().progress(),Default::default());}owner.close_step(grant(d)).unwrap();}panic!("partial IDML version close stalled");}
  |
```

## Error 8 (🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:9)

```text
error[E0061]: this method takes 5 arguments but 1 argument was supplied
 --> 🧪️tests/../🚪️io/🛂️admission/🔢️version/🧳️retained/🧪️tests/🦀️.rs:9:260
  |
9 | ...ess(),Default::default());}owner.close_step(grant(d)).unwrap();}panic!("partial IDML version close stalled");}
  |                                     ^^^^^^^^^^----------
  |                                               ||
  |                                               |expected `usize`, found `RetainedCloneGrant`
  |                                               multiple arguments are missing
  |
note: method defined here
 --> .semio-offload/p/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🚪️io/🛂️admission/🔢️version/🧳️retained/🦀️.rs:60:11
help: provide the arguments
  |
9 - fn close(owner:&mut RetainedIdmlVersion){owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){return;}let d=owner.close_demand(4096).unwrap();for g in underfunded(d){assert_eq!(owner.close_step(g).unwrap().progress(),Default::default());}owner.close_step(grant(d)).unwrap();}panic!("partial IDML version close stalled");}
9 + fn close(owner:&mut RetainedIdmlVersion){owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){return;}let d=owner.close_demand(4096).unwrap();for g in underfunded(d){assert_eq!(owner.close_step(g).unwrap().progress(),Default::default());}owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */, /* &mut Flight */, /* bool */, /* &mut u128 */).unwrap();}panic!("partial IDML version close stalled");}
  |
```
