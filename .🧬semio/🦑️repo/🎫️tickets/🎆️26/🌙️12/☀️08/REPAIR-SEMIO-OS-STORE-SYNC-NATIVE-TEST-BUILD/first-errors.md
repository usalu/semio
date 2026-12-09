# 🩹 First Errors of `semio-os-store-sync-native` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T19:16:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:414)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:414:31
    |
414 | ...riginal,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(er...
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------------------------------- argument #3 of type `&mut std::option::Option<usize>` is missing
    |
note: associated function defined here
   --> 🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🦀️.rs:24:12
    |
 24 |     pub fn admit(original:String,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOutcome<(Self,RetainedClon...
    |            ^^^^^
help: provide the argument
    |
414 -         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
414 +         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(), self.actor_identity_grant, /* &mut std::option::Option<usize> */).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:405)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:405:31
    |
405 | ...riginal,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(er...
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------------------------------- argument #3 of type `&mut std::option::Option<usize>` is missing
    |
note: associated function defined here
   --> 🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🦀️.rs:24:12
    |
 24 |     pub fn admit(original:String,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOutcome<(Self,RetainedClon...
    |            ^^^^^
help: provide the argument
    |
405 -         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
405 +         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(), self.actor_identity_grant, /* &mut std::option::Option<usize> */).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:414)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:414:31
    |
414 | ...riginal,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(er...
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------------------------------- argument #3 of type `&mut std::option::Option<usize>` is missing
    |
note: associated function defined here
   --> 🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🦀️.rs:24:12
    |
 24 |     pub fn admit(original:String,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOutcome<(Self,RetainedClon...
    |            ^^^^^
help: provide the argument
    |
414 -         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
414 +         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(), self.actor_identity_grant, /* &mut std::option::Option<usize> */).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:405)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs:405:31
    |
405 | ...riginal,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(er...
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------------------------------- argument #3 of type `&mut std::option::Option<usize>` is missing
    |
note: associated function defined here
   --> 🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🦀️.rs:24:12
    |
 24 |     pub fn admit(original:String,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOutcome<(Self,RetainedClon...
    |            ^^^^^
help: provide the argument
    |
405 -         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(),self.actor_identity_grant).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
405 +         let(original,receipt)=semio_framework_value::SharedUtf8::admit(actor.to_owned(), self.actor_identity_grant, /* &mut std::option::Option<usize> */).result.unwrap_or_else(|(error,_)|panic!("original fixture actor admission: {error}"));add_actor_identity_progress(&mut self.actor_identity_progress,receipt);self.socket_actor = Some(original);
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:17)

```text
error[E0277]: `lifted_sync::FolderEvent` doesn't implement `Debug`
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:17:29
     |
  17 |         let error = outcome.expect_err("failed flush cannot acknowledge").to_string();
     |                             ^^^^^^^^^^ the trait `Debug` is not implemented for `lifted_sync::FolderEvent`
     |
help: the trait `Debug` is conditionally implemented for `std::option::Option<T>`
    --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/option.rs:592:16
     |
 592 | #[derive(Copy, Debug, Hash)]
     |                ^^^^^
...
 598 | pub enum Option<T> {
     |                 - unsatisfied requirement introduced here: `lifted_sync::FolderEvent: Debug`
     = note: required for `std::option::Option<lifted_sync::FolderEvent>` to implement `Debug`
note: required by a bound in `Result::<T, E>::expect_err`
    --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/result.rs:1293:12
     |
1291 |     pub fn expect_err(self, msg: &str) -> E
     |            ---------- required by a bound in this associated function
1292 |     where
1293 |         T: fmt::Debug,
     |            ^^^^^^^^^^ required by this bound in `Result::<T, E>::expect_err`
help: consider annotating `lifted_sync::FolderEvent` with `#[derive(Debug)]`
    -->  🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/../../📥️lifted/🔄️sync/🦀️.rs:44:1
     |
  44 + #[derive(Debug)]
  45 | struct FolderEvent {
     |
```
