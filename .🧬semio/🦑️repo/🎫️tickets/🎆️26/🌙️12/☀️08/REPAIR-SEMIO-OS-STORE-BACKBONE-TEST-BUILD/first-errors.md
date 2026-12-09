# 🩹 First Errors of `semio-os-store-backbone` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T19:16:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/../../🧪️wake/🦀️.rs:25)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/../../🧪️wake/🦀️.rs:25:67
   |
25 | ... 64, |effect| semio_framework_value::close_factory_ticket(&mut owner, effect)).unwrap().expect("quote admitted");
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^             ------ argument #2 of type `usize` is missing
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../../🎟️tickets/🦀️.rs:13:8
   |
13 | pub fn close_factory_ticket<T:ErasedSnapshotRetirement+?Sized>(slot:&mut Option<Box<T>>,body:usize,effect:&mut crate::RetainedAlloca...
   |        ^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
25 |         let (outcome, _) = wallet.run_settled(grant, 64, |effect| semio_framework_value::close_factory_ticket(&mut owner, /* usize */, effect)).unwrap().expect("quote admitted");
   |                                                                                                                           ++++++++++++
```
