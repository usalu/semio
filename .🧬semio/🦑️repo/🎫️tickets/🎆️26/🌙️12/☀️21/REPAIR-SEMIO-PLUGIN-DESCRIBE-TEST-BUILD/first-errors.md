# 🩹 First Errors of `semio-plugin-describe` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-server at 2026-12-21T14:49:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-routers -p semio-plugin-job-ledger -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-describe-emitter -p semio-plugin-describe-stage -p semio-plugin-document-media -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛂️descriptor-emission/🦀️.rs:81)

```text
error[E0046]: not all trait items implemented, missing: `original_query_actor`, `post_apply_edge_context`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛂️descriptor-emission/🦀️.rs:81:1
   |
81 |   impl actor_bindings::semio::framework::pure::HostWithStore<DescribeHostState> for wasmtime::component::HasSelf<DescribeHostState> {
   |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `original_query_actor`, `post_apply_edge_context` in implementation
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛂️descriptor-emission/../🧪️tests/🔬️actor-bindings/🦀️.rs:5:1
   |
 5 | / wasmtime::component::bindgen!({
 6 | |     world: "actor",
 7 | |     path: "../../../🧬️schema",
 8 | |     exports: {
...  |
15 | |     },
16 | | });
   | |  -
   | |  |
   | |__`original_query_actor` from trait
   |    `post_apply_edge_context` from trait
```
