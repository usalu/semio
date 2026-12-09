# 🩹 First Errors of `semio-plugin-tests-19` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-09T02:12:22Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-app -p semio-plugin-instance-dispatch -p semio-plugin-instance-render -p semio-plugin-instance-surface -p semio-plugin-instance-extension -p semio-plugin-instance-construction -p semio-plugin-instance-commands -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:78)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:78:104
   |
78 | ..._thread(||publication.close_step(denied).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_byte...
   |                          ^^^^^^^^^^--------
   |                                    ||
   |                                    |expected `usize`, found `RetainedCloneGrant`
   |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📜️contract/📦️packages/🦀️rust/../../🔏️pack-authority-and-publication/🦀️.rs:53:8
   |
53 |     fn close_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::Orig...
   |        ^^^^^^^^^^
help: provide the argument
   |
78 -             for denied in denials{let(step,heap)=observe_heap_allocations_on_this_thread(||publication.close_step(denied).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(!publication.terminal_is_empty());}
78 +             for denied in denials{let(step,heap)=observe_heap_allocations_on_this_thread(||publication.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(!publication.terminal_is_empty());}
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:78)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:78:123
   |
78 | ...close_step(denied).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes)...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:79)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:79:82
   |
79 | ..._thread(||publication.close_step(grant).unwrap());let receipt=step.progress();assert!(receipt.fits(grant));assert_eq!((heap.reque...
   |                          ^^^^^^^^^^-------
   |                                    ||
   |                                    |expected `usize`, found `RetainedCloneGrant`
   |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📜️contract/📦️packages/🦀️rust/../../🔏️pack-authority-and-publication/🦀️.rs:53:8
   |
53 |     fn close_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::Orig...
   |        ^^^^^^^^^^
help: provide the argument
   |
79 -             let(step,heap)=observe_heap_allocations_on_this_thread(||publication.close_step(grant).unwrap());let receipt=step.progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(matches!(step,RetainedCloneStep::Progress(_)));births+=receipt.retained_capacity_bytes;releases+=receipt.released_bytes;turns+=1;
79 +             let(step,heap)=observe_heap_allocations_on_this_thread(||publication.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());let receipt=step.progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(matches!(step,RetainedCloneStep::Progress(_)));births+=receipt.retained_capacity_bytes;releases+=receipt.released_bytes;turns+=1;
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:79)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🎚️window-config/../../../../🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs:79:100
   |
79 | ....close_step(grant).unwrap());let receipt=step.progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.relea...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🫧️window-transient/../../../../🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/🦀️.rs:39)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍆️tests-19/📦️packages/🦀️rust/../../../../🪝️mounts/🌱️wp1-foundation/🧪️test-hosts/🫧️window-transient/../../../../🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/🦀️.rs:39:20
   |
29 | ...registry:&mut WindowTransientOwnerRegistry,publication:&mut dyn ErasedWindowTransientPublication,grant:store::os_store::one_item::ArtifactStoreOneItemGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance,Fault>{
   |                                                                                                                                                                                                               -------------------------------------------------------------------------------- expected `Result<ArtifactStoreOneItemAdvance, semio_framework_diagnostic::Fault>` because of return type
...
39 | ...rn advance;
   |       ^^^^^^^ expected `Result<_, Fault>`, found `Result<ArtifactStoreOneItemAdvance, _>`
   |
   = note: expected enum `Result<_, semio_framework_diagnostic::Fault>`
              found enum `Result<_, PluginLifecyclePrimary>`
```
