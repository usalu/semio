# 🩹 First Errors of `semio-plugin-decl-tool-contract` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:27:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-original-job-ownership -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32)

```text
error[E0308]: mismatched types
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32:444
     |
  32 | ...t counts=(std::sync::Arc::strong_count(&peer.inner),std::sync::Arc::strong_count(&peer.inference));let(progress,work,heap)=alia...
     |              ---------------------------- ^^^^^^^^^^^ expected `&Arc<_, _>`, found `&Option<Arc<MountedOwnerCellV1<_>>>`
     |              |
     |              arguments to this function are incorrect
     |
     = note: expected reference `&Arc<_, _>`
                found reference `&std::option::Option<Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>, std::alloc::Global>>`
note: associated function defined here
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/sync.rs:2026:12
     |
2026 |     pub fn strong_count(this: &Self) -> usize {
     |            ^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32)

```text
error[E0308]: mismatched types
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32:486
     |
  32 | ....inner),std::sync::Arc::strong_count(&peer.inference));let(progress,work,heap)=alias_turn(&mut alias,denied,stock.fuel,&cancel,...
     |            ---------------------------- ^^^^^^^^^^^^^^^ expected `&Arc<_, _>`, found `&Option<Arc<RetainedOwnerGate<_>>>`
     |            |
     |            arguments to this function are incorrect
     |
     = note: expected reference `&Arc<_, _>`
                found reference `&std::option::Option<Arc<semio_framework_value::retirement::controlled::RetainedOwnerGate<InstanceInferenceSessions>, std::alloc::Global>>`
note: associated function defined here
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/sync.rs:2026:12
     |
2026 |     pub fn strong_count(this: &Self) -> usize {
     |            ^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32)

```text
error[E0308]: mismatched types
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32:752
     |
  32 | ...sert_eq!((std::sync::Arc::strong_count(&peer.inner),std::sync::Arc::strong_count(&peer.inference)),counts);assert_eq!(peer.with...
     |              ---------------------------- ^^^^^^^^^^^ expected `&Arc<_, _>`, found `&Option<Arc<MountedOwnerCellV1<_>>>`
     |              |
     |              arguments to this function are incorrect
     |
     = note: expected reference `&Arc<_, _>`
                found reference `&std::option::Option<Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>, std::alloc::Global>>`
note: associated function defined here
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/sync.rs:2026:12
     |
2026 |     pub fn strong_count(this: &Self) -> usize {
     |            ^^^^^^^^^^^^
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32)

```text
error[E0308]: mismatched types
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/../../../👷️job/🧪️inference-close/🦀️.rs:32:794
     |
  32 | ....inner),std::sync::Arc::strong_count(&peer.inference)),counts);assert_eq!(peer.with_inference_session_cold("same",String::new,|...
     |            ---------------------------- ^^^^^^^^^^^^^^^ expected `&Arc<_, _>`, found `&Option<Arc<RetainedOwnerGate<_>>>`
     |            |
     |            arguments to this function are incorrect
     |
     = note: expected reference `&Arc<_, _>`
                found reference `&std::option::Option<Arc<semio_framework_value::retirement::controlled::RetainedOwnerGate<InstanceInferenceSessions>, std::alloc::Global>>`
note: associated function defined here
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/sync.rs:2026:12
     |
2026 |     pub fn strong_count(this: &Self) -> usize {
     |            ^^^^^^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:18)

```text
error[E0599]: no method named `try_lock` found for enum `std::option::Option<T>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:18:118
   |
18 | ...er.try_lock().unwrap();lease.as_any_mut().downcast_mut::<Counter>().unwrap().closed=true;panic!("intentional original owner poiso...
   |       ^^^^^^^^ method not found in `std::option::Option<Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>>>`
   |
note: the method `try_lock` exists on the type `Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🔗️alias/🦀️.rs:16:2
   |
16 |  pub fn try_lock(&self)->Result<MountedOwnerCellGuardV1<'_,T>,MountedOwnerCellErrorV1>{match self.state.compare_exchange(0,1,Orderin...
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: consider using `Option::expect` to unwrap the `Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>>` value, panicking if the value is an `Option::None`
   |
18 |   if row["gate"]=="poison"{let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut lease=handle.inner.expect("REASON").try_lock().unwrap();lease.as_any_mut().downcast_mut::<Counter>().unwrap().closed=true;panic!("intentional original owner poison")}));}
   |                                                                                                                     +++++++++++++++++
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:19)

```text
error[E0599]: no method named `try_lock` found for enum `std::option::Option<T>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:19:54
   |
19 | ...er.try_lock().unwrap());let identity=std::sync::Arc::as_ptr(&handle.inner);let mut calls=0;
   |       ^^^^^^^^ method not found in `std::option::Option<Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>>>`
   |
note: the method `try_lock` exists on the type `Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🔗️alias/🦀️.rs:16:2
   |
16 |  pub fn try_lock(&self)->Result<MountedOwnerCellGuardV1<'_,T>,MountedOwnerCellErrorV1>{match self.state.compare_exchange(0,1,Orderin...
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: consider using `Option::expect` to unwrap the `Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>>` value, panicking if the value is an `Option::None`
   |
19 |   let held=(row["gate"]=="busy").then(||handle.inner.expect("REASON").try_lock().unwrap());let identity=std::sync::Arc::as_ptr(&handle.inner);let mut calls=0;
   |                                                     +++++++++++++++++
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:19)

```text
error[E0308]: mismatched types
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:19:111
     |
  19 | ...et identity=std::sync::Arc::as_ptr(&handle.inner);let mut calls=0;
     |                ---------------------- ^^^^^^^^^^^^^ expected `&Arc<_, _>`, found `&Option<Arc<MountedOwnerCellV1<_>>>`
     |                |
     |                arguments to this function are incorrect
     |
     = note: expected reference `&Arc<_, _>`
                found reference `&std::option::Option<Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>, std::alloc::Global>>`
note: associated function defined here
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/sync.rs:1830:12
     |
1830 |     pub fn as_ptr(this: &Self) -> *const T {
     |            ^^^^^^
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:23)

```text
error[E0308]: mismatched types
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🛬️lifted/👷️job/🧪️mutation/🦀️.rs:23:120
     |
  23 | ...&&identity==std::sync::Arc::as_ptr(&handle.inner);drop(result);
     |                ---------------------- ^^^^^^^^^^^^^ expected `&Arc<_, _>`, found `&Option<Arc<MountedOwnerCellV1<_>>>`
     |                |
     |                arguments to this function are incorrect
     |
     = note: expected reference `&Arc<_, _>`
                found reference `&std::option::Option<Arc<MountedOwnerCellV1<(dyn ArtifactInstanceOperationOwner + 'static)>, std::alloc::Global>>`
note: associated function defined here
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/sync.rs:1830:12
     |
1830 |     pub fn as_ptr(this: &Self) -> *const T {
     |            ^^^^^^
```
