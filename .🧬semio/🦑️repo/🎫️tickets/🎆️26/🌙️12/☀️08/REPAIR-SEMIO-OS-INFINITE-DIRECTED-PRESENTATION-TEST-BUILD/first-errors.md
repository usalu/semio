# 🩹 First Errors of `semio-os-infinite-directed-presentation` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T08:44:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/📦️packages/🦀️rust/../../🗂️expanded/🛬️receive/🎟️work/🧪️tests/🦀️.rs:12)

```text
error[E0433]: cannot find `testing` in `semio_framework_value`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/📦️packages/🦀️rust/../../🗂️expanded/🛬️receive/🎟️work/🧪️tests/🦀️.rs:12:52
   |
12 | ...   let(source,_,_)=semio_framework_value::testing::admit_owned_source(DslValue::Array(input.iter().cloned().map(DslValue::String)...
   |                                              ^^^^^^^ could not find `testing` in `semio_framework_value`
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust/🦀️.rs:32:9
   |
30 | #[cfg(feature="testkit")]
   |       ----------------- the item is gated behind the `testkit` feature
31 | #[path="../../🧪️testing/🧾️wire/🦀️.rs"]
32 | pub mod testing;
   |         ^^^^^^^
```
