# 🩹 First Errors of `semio-plugin-tests-17` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-09T02:12:22Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-app -p semio-plugin-instance-dispatch -p semio-plugin-instance-render -p semio-plugin-instance-surface -p semio-plugin-instance-extension -p semio-plugin-instance-construction -p semio-plugin-instance-commands -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:69)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:69:25
   |
69 |     control.commit_work(native)?;observed=native;prepared=true;Ok(())
   |             ----------- ^^^^^^ expected `u128`, found `u64`
   |             |
   |             arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🎟️work/🦀️.rs:37:9
   |
37 |  pub fn commit_work(&mut self,actual:u128)->Result<(),ValueError>{self.work.commit(actual)}
   |         ^^^^^^^^^^^
help: you can convert a `u64` to a `u128`
   |
69 |     control.commit_work(native.into())?;observed=native;prepared=true;Ok(())
   |                               +++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:601)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:601:276
    |
601 | ...(cx,retained,advance)}advance});
    |                          ^^^^^^^ expected `Result<_, String>`, found `Result<ArtifactStoreOneItemAdvance, _>`
    |
    = note: expected enum `Result<_, std::string::String>`
               found enum `Result<_, JsonBorrowError>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:615)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:615:277
    |
615 | ...(cx,retained,advance)}advance});
    |                          ^^^^^^^ expected `Result<_, String>`, found `Result<ArtifactStoreOneItemAdvance, _>`
    |
    = note: expected enum `Result<_, std::string::String>`
               found enum `Result<_, JsonBorrowError>`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:814)

```text
error[E0599]: no associated function or constant named `admit` found for struct `SharedOriginalStorage<_>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍅️tests-17/📦️packages/🦀️rust/../../../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-2/../../../../../🧪️tests/♻️publication-retirement-authority/🦀️.rs:814:114
    |
814 | ...::SharedOriginalStorage::admit(semio_plugin_decl_views::child_view::ChildContentView::EMPTY,semio_framework_value::RetainedClone...
    |                             ^^^^^ associated function or constant not found in `SharedOriginalStorage<_>`
    |
note: if you're trying to build a new `SharedOriginalStorage<_>` consider using one of the following associated functions:
      SharedOriginalStorage::<T>::from_cold
      SharedOriginalStorage::<T>::from_raw
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️allocation-return/📦️packages/🦀️rust/../../🔗️shared/📦️original/🦀️.rs:63:2
    |
 63 |  pub fn from_cold(value:T)->Self{Self{source:ManuallyDrop::new(Some(Arc::new(Allocation{aliases:AtomicUsize::new(1),value:UnsafeCel...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
150 |  pub unsafe fn from_raw(pointer:*const())->Self{Self{source:ManuallyDrop::new(Some(unsafe{Arc::from_raw(pointer.cast::<Allocation<T...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: there is an associated function `admit_from` with a similar name
    |
814 |         captured_child_content: semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage::admit_from(semio_plugin_decl_views::child_view::ChildContentView::EMPTY,semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8},&mut None).result.ok().map(|(storage,_)|storage),
    |                                                                                                                       +++++
```
