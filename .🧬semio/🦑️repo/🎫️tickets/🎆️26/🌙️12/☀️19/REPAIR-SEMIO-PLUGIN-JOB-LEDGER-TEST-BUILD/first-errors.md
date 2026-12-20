# 🩹 First Errors of `semio-plugin-job-ledger` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T19:14:39Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-routers -p semio-plugin-job-ledger -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-describe-emitter -p semio-plugin-describe-stage -p semio-plugin-document-media -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/🦀️.rs:166)

```text
error[E0277]: the size for values of type `[u8]` cannot be known at compilation time
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/🦀️.rs:166:66
    |
166 |     if let Some(live) = transport.take_jobs_snapshot().and_then(|bytes| decode_live_jobs(&bytes)) {
    |                                                                  ^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `[u8]`
    = note: all function arguments must have a statically known size
    = help: unsized fn params are gated as an unstable feature
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/🦀️.rs:166)

```text
error[E0277]: the size for values of type `[LiveJob]` cannot be known at compilation time
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/🦀️.rs:166:12
    |
166 |     if let Some(live) = transport.take_jobs_snapshot().and_then(|bytes| decode_live_jobs(&bytes)) {
    |            ^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `[LiveJob]`
note: required by a bound in `Some`
   --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/core/src/option.rs:598:17
    |
598 | pub enum Option<T> {
    |                 ^ required by this bound in `Some`
...
606 |     Some(#[stable(feature = "rust1", since = "1.0.0")] T),
    |     ---- required by a bound in this tuple variant
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/🦀️.rs:161)

```text
error[E0433]: cannot find module or crate `semio_plugin_host_process_transport` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/💼️spawned-job-ledger/🦀️.rs:161:44
    |
161 | pub async fn mirror_child_jobs(transport: &semio_plugin_host_process_transport::ProcessTransport) {
    |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_host_process_transport`
    |
    = help: if you wanted to use a crate named `semio_plugin_host_process_transport`, use `cargo add semio_plugin_host_process_transport` to add it to your `Cargo.toml`
```
