# 🩹 First Errors of `semio-plugin-host-imports` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T18:42:47Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-decl-viewer-actions -p semio-plugin-decl-media-export-retirement -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📥️imports/🦀️.rs:964)

```text
error[E0046]: not all trait items implemented, missing: `original_query_actor`, `post_apply_edge_context`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📥️imports/🦀️.rs:964:1
    |
964 | impl host_async_bindings::semio::framework::pure::HostWithStore<AsyncActorHostState> for HasSelf<AsyncActorHostState> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `original_query_actor`, `post_apply_edge_context` in implementation
    |
    = help: implement the missing item: `fn original_query_actor(_: &Accessor<AsyncActorHostState, Self>, _: u32) -> impl std::future::Future<Output = i32> + std::marker::Send { todo!() }`
    = help: implement the missing item: `fn post_apply_edge_context(_: &Accessor<AsyncActorHostState, Self>, _: u32) -> impl std::future::Future<Output = i32> + std::marker::Send { todo!() }`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📥️imports/🦀️.rs:443)

```text
error[E0004]: non-exhaustive patterns: `semio_plugin_host_wit::wit_effects::Effect::HostRequestCompletionAck(_)`, `semio_plugin_host_wit::wit_effects::Effect::DocumentOriginalOpen(_)`, `semio_plugin_host_wit::wit_effects::Effect::DocumentOriginalPoll(_)` and 8 more not covered
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📥️imports/🦀️.rs:443:14
    |
443 |     Ok(match effect {
    |              ^^^^^^ patterns `semio_plugin_host_wit::wit_effects::Effect::HostRequestCompletionAck(_)`, `semio_plugin_host_wit::wit_effects::Effect::DocumentOriginalOpen(_)`, `semio_plugin_host_wit::wit_effects::Effect::DocumentOriginalPoll(_)` and 8 more not covered
    |
note: `semio_plugin_host_wit::wit_effects::Effect` defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔗️wit-bindings/🦀️.rs:23:4
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔗️wit-bindings/🦀️.rs:35:6
    |
    = note: not covered
    = note: the matched value is of type `semio_plugin_host_wit::wit_effects::Effect`
    = note: this error originates in the macro `semio_plugin_host_engine::wasm::component::bindgen` (in Nightly builds, run with -Z macro-backtrace for more info)
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern as shown, or multiple match arms
    |
569 ~         },
570 ~         _ => todo!(),
    |
```
