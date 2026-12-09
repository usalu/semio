# 🩹 First Errors of `semio-plugin-host-shard-laws` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:41:48Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-routers -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-document-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:74)

```text
error[E0277]: `Result<(), JsonBorrowError>` is not a future
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:74:123
   |
74 | ...on_this_thread(||semio_framework_async::poll::resolve_ready(identity.with_identity(async|_identity|{})));measure("empty with_iden...
   |                     ------------------------------------------ ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Result<(), JsonBorrowError>` is not a future
   |                     |
   |                     required by a bound introduced by this call
   |
   = help: the trait `Future` is not implemented for `Result<(), JsonBorrowError>`
note: required by a bound in `resolve_ready`
  --> 🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust/../../🔂️poll/🦀️.rs:3:25
   |
 3 | pub fn resolve_ready<F: std::future::Future>(fut: F) -> F::Output {
   |                         ^^^^^^^^^^^^^^^^^^^ required by this bound in `resolve_ready`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:76)

```text
error[E0599]: no method named `execute_turn` found for enum `GuestRuntimes` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:76:180
    |
 76 | ...ntity(async|identity|{let _turn=runtime.execute_turn(&mut instance,&mut [],budget,identity).await;})));measure("with_identity pl...
    |                                            ^^^^^^^^^^^^ method not found in `GuestRuntimes`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🎭️guest-runtime/🧱️guest-types-and-runtime-trait/🦀️.rs:201:11
    |
201 |  async fn execute_turn(&self, inst: &mut GuestInstance, events: &mut [Event], budget: Budget, identity: &mut semio_os_vcs::io::bina...
    |           ------------ the method is available for `GuestRuntimes` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `GuestRuntime` which provides `execute_turn` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_plugin_host_guest_runtime::GuestRuntime;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:76)

```text
error[E0277]: `Result<(), JsonBorrowError>` is not a future
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:76:123
   |
76 | ...(||semio_framework_async::poll::resolve_ready(identity.with_identity(async|identity|{let _turn=runtime.execute_turn(&mut instance,&mut [],budget,identity).await;})));...
   |       ------------------------------------------ ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Result<(), JsonBorrowError>` is not a future
   |       |
   |       required by a bound introduced by this call
   |
   = help: the trait `Future` is not implemented for `Result<(), JsonBorrowError>`
note: required by a bound in `resolve_ready`
  --> 🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust/../../🔂️poll/🦀️.rs:3:25
   |
 3 | pub fn resolve_ready<F: std::future::Future>(fut: F) -> F::Output {
   |                         ^^^^^^^^^^^^^^^^^^^ required by this bound in `resolve_ready`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:77)

```text
error[E0599]: no method named `execute_turn` found for enum `GuestRuntimes` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:77:179
    |
 77 | ...entity(async|identity|{let turn=runtime.execute_turn(&mut instance,&mut [],budget,identity).await;drop(turn);})));measure("with_...
    |                                            ^^^^^^^^^^^^ method not found in `GuestRuntimes`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🎭️guest-runtime/🧱️guest-types-and-runtime-trait/🦀️.rs:201:11
    |
201 |  async fn execute_turn(&self, inst: &mut GuestInstance, events: &mut [Event], budget: Budget, identity: &mut semio_os_vcs::io::bina...
    |           ------------ the method is available for `GuestRuntimes` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `GuestRuntime` which provides `execute_turn` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_plugin_host_guest_runtime::GuestRuntime;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:77)

```text
error[E0277]: `Result<(), JsonBorrowError>` is not a future
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:77:123
   |
77 | ...(||semio_framework_async::poll::resolve_ready(identity.with_identity(async|identity|{let turn=runtime.execute_turn(&mut instance,&mut [],budget,identity).await;drop(turn);})));...
   |       ------------------------------------------ ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Result<(), JsonBorrowError>` is not a future
   |       |
   |       required by a bound introduced by this call
   |
   = help: the trait `Future` is not implemented for `Result<(), JsonBorrowError>`
note: required by a bound in `resolve_ready`
  --> 🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust/../../🔂️poll/🦀️.rs:3:25
   |
 3 | pub fn resolve_ready<F: std::future::Future>(fut: F) -> F::Output {
   |                         ^^^^^^^^^^^^^^^^^^^ required by this bound in `resolve_ready`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:74)

```text
error[E0277]: `Result<(), JsonBorrowError>` is not a future
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🧪️tests/🏛️laws/../../🪪️identity/🧪️tests/🦀️.rs:74:80
   |
74 | ...on_this_thread(||semio_framework_async::poll::resolve_ready(identity.with_identity(async|_identity|{})));measure("empty with_iden...
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Result<(), JsonBorrowError>` is not a future
   |
   = help: the trait `Future` is not implemented for `Result<(), JsonBorrowError>`
```
