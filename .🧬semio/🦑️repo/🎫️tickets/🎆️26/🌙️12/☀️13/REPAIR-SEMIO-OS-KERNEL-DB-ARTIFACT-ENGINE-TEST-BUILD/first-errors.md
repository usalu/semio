# 🩹 First Errors of `semio-os-kernel-db-artifact-engine` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:32:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📜️history-replay-and-staging-laws/🦀️.rs:315)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📜️history-replay-and-staging-laws/🦀️.rs:315:34
    |
315 |         actor: protocol::ActorId(actor.to_string()),
    |                ----------------- ^^^^^^^^^^^^^^^^^ expected `SharedUtf8`, found `String`
    |                |
    |                arguments to this struct are incorrect
    |
note: tuple struct defined here
   --> 🧰️framework/🔨️modules/📡️replication/🆔️ids/📦️packages/🦀️rust/../../🦀️.rs:23:12
    |
 23 | pub struct ActorId(pub semio_framework_value::SharedUtf8);
    |            ^^^^^^^
help: call `Into::into` on this expression to convert `std::string::String` into `SharedUtf8`
    |
315 |         actor: protocol::ActorId(actor.to_string().into()),
    |                                                   +++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📜️history-replay-and-staging-laws/🦀️.rs:102)

```text
error[E0599]: no method named `poll` found for struct `std::pin::Pin<&mut db_artifact_history::HistoryReplayFuture>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📜️history-replay-and-staging-laws/🦀️.rs:102:41
    |
102 |             match Pin::new(&mut replay).poll(context) {
    |                                         ^^^^
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/future/future.rs:113:8
    |
113 |     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    |        ---- the method is available for `std::pin::Pin<&mut db_artifact_history::HistoryReplayFuture>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Future` which provides `poll` is implemented but not in scope; perhaps you want to import it
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:1:1
    |
  1 + use std::future::Future;
    |
help: there is a method `try_poll` with a similar name
    |
102 |             match Pin::new(&mut replay).try_poll(context) {
    |                                         ++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/↩️preview-query-and-actor-laws/🦀️.rs:252)

```text
error[E0599]: no method named `poll` found for struct `std::pin::Pin<&mut db_artifact_history::HistoryReplayFuture>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/↩️preview-query-and-actor-laws/🦀️.rs:252:96
    |
252 |         assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Pin::new(&mut replay).poll(&mut context))).is_err());
    |                                                                                                ^^^^
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/future/future.rs:113:8
    |
113 |     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    |        ---- the method is available for `std::pin::Pin<&mut db_artifact_history::HistoryReplayFuture>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Future` which provides `poll` is implemented but not in scope; perhaps you want to import it
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:1:1
    |
  1 + use std::future::Future;
    |
help: there is a method `try_poll` with a similar name
    |
252 |         assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Pin::new(&mut replay).try_poll(&mut context))).is_err());
    |                                                                                                ++++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/↩️preview-query-and-actor-laws/🦀️.rs:258)

```text
error[E0599]: no method named `poll` found for struct `std::pin::Pin<&mut db_artifact_history::HistoryReplayFuture>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/↩️preview-query-and-actor-laws/🦀️.rs:258:38
    |
258 |             if Pin::new(&mut replay).poll(&mut context).is_ready() {
    |                                      ^^^^
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/future/future.rs:113:8
    |
113 |     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    |        ---- the method is available for `std::pin::Pin<&mut db_artifact_history::HistoryReplayFuture>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Future` which provides `poll` is implemented but not in scope; perhaps you want to import it
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:1:1
    |
  1 + use std::future::Future;
    |
help: there is a method `try_poll` with a similar name
    |
258 |             if Pin::new(&mut replay).try_poll(&mut context).is_ready() {
    |                                      ++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/↩️preview-query-and-actor-laws/🦀️.rs:287)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/↩️preview-query-and-actor-laws/🦀️.rs:287:34
    |
287 |         actor: protocol::ActorId(actor.to_string()),
    |                ----------------- ^^^^^^^^^^^^^^^^^ expected `SharedUtf8`, found `String`
    |                |
    |                arguments to this struct are incorrect
    |
note: tuple struct defined here
   --> 🧰️framework/🔨️modules/📡️replication/🆔️ids/📦️packages/🦀️rust/../../🦀️.rs:23:12
    |
 23 | pub struct ActorId(pub semio_framework_value::SharedUtf8);
    |            ^^^^^^^
help: call `Into::into` on this expression to convert `std::string::String` into `SharedUtf8`
    |
287 |         actor: protocol::ActorId(actor.to_string().into()),
    |                                                   +++++++
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📍️member-wal-fence/🦀️.rs:57)

```text
error[E0499]: cannot borrow `cursor` as mutable more than once at a time
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📍️member-wal-fence/🦀️.rs:57:54
   |
56 |         match cursor.next_transaction_step().await.unwrap() {
   |               ---------------------------------------------
   |               |
   |               first mutable borrow occurs here
   |               a temporary with access to the first borrow is created here ...
57 |             db_wal_log::WalCommittedStep::Yield => { cursor.renew_step().unwrap(); semio_framework_async::yield_once().await; },
   |                                                      ^^^^^^ second mutable borrow occurs here
...
82 |     }
   |     - ... and the first borrow might be used here, when that temporary is dropped and runs the destructor for type `WalCommittedStep<'_, '_, WalRef<'_>>`
```
