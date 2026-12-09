# 🩹 First Errors of `semio-os-kernel-db-storage-memory` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T17:10:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:440)

```text
error[E0433]: cannot find module or crate `serde` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:440:10
    |
440 | #[derive(serde::Deserialize)]
    |          ^^^^^ use of unresolved module or unlinked crate `serde`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:449)

```text
error[E0433]: cannot find module or crate `serde` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:449:23
    |
449 | #[derive(Clone, Copy, serde::Deserialize)]
    |                       ^^^^^ use of unresolved module or unlinked crate `serde`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:450)

```text
error: cannot find attribute `serde` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:450:3
    |
450 | #[serde(tag = "category", rename_all = "snake_case")]
    |   ^^^^^
    |
help: `serde` is an attribute that can be used by the derive macros `Deserialize` and `Serialize`, you might be missing a `derive` attribute
    |
451 + #[derive(Deserialize, Serialize)]
452 | enum FaultCategoryFixture {
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:184)

```text
error[E0599]: no method named `poll` found for struct `std::pin::Pin<&mut WalWriterRelease>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:184:40
    |
184 |         assert!(Pin::new(&mut release).poll(&mut std::task::Context::from_waker(&waker)).is_pending());
    |                                        ^^^^ method not found in `std::pin::Pin<&mut WalWriterRelease>`
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/future/future.rs:113:8
    |
113 |     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    |        ---- the method is available for `std::pin::Pin<&mut WalWriterRelease>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Future` which provides `poll` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::future::Future;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:203)

```text
error[E0599]: no method named `poll` found for struct `std::pin::Pin<&mut WalWriterRelease>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:203:45
    |
203 |     assert!(matches!(Pin::new(&mut release).poll(&mut std::task::Context::from_waker(&waker)), std::task::Poll::Ready(Ok(()))));
    |                                             ^^^^ method not found in `std::pin::Pin<&mut WalWriterRelease>`
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/future/future.rs:113:8
    |
113 |     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    |        ---- the method is available for `std::pin::Pin<&mut WalWriterRelease>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Future` which provides `poll` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::future::Future;
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:225)

```text
error[E0599]: no method named `poll` found for struct `std::pin::Pin<&mut WalWriterRelease>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:225:40
    |
225 |         assert!(Pin::new(&mut release).poll(&mut std::task::Context::from_waker(&waker)).is_pending());
    |                                        ^^^^ method not found in `std::pin::Pin<&mut WalWriterRelease>`
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/future/future.rs:113:8
    |
113 |     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    |        ---- the method is available for `std::pin::Pin<&mut WalWriterRelease>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Future` which provides `poll` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::future::Future;
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:234)

```text
error[E0599]: no method named `poll` found for struct `std::pin::Pin<&mut WalWriterRelease>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:234:48
    |
234 |     let failure = match Pin::new(&mut release).poll(&mut std::task::Context::from_waker(&waker)) {
    |                                                ^^^^ method not found in `std::pin::Pin<&mut WalWriterRelease>`
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/future/future.rs:113:8
    |
113 |     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    |        ---- the method is available for `std::pin::Pin<&mut WalWriterRelease>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Future` which provides `poll` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::future::Future;
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:238)

```text
error[E0599]: no method named `error` found for type `!` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🗃️memory/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:238:21
    |
238 |     assert!(failure.error().to_string().contains("exact writer unlock fault"));
    |                     ^^^^^ method not found in `!`
```
