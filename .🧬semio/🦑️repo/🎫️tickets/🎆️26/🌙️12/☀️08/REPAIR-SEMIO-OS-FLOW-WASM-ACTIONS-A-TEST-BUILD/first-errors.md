# 🩹 First Errors of `semio-os-flow-wasm-actions-a` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:00:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../../🧵️dag-input/🦀️.rs:113)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../../🧵️dag-input/🦀️.rs:113:17
    |
113 |     #[cfg(test)]fn operation(&self)->u16{self.operation}
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a member of trait `FlowActionState`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:11)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:11:5
   |
11 | /     fn operation(&self) -> u16 {
12 | |         2_504
13 | |     }
   | |_____^ not a member of trait `FlowActionState`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:50)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:50:5
   |
50 | /     fn operation(&self) -> u16 {
51 | |         2_505
52 | |     }
   | |_____^ not a member of trait `FlowActionState`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:94)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:94:5
   |
94 | /     fn operation(&self) -> u16 {
95 | |         2_506
96 | |     }
   | |_____^ not a member of trait `FlowActionState`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:138)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:138:5
    |
138 | /     fn operation(&self) -> u16 {
139 | |         2_507
140 | |     }
    | |_____^ not a member of trait `FlowActionState`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:183)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:183:5
    |
183 | /     fn operation(&self) -> u16 {
184 | |         2_508
185 | |     }
    | |_____^ not a member of trait `FlowActionState`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:228)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:228:5
    |
228 | /     fn operation(&self) -> u16 {
229 | |         2_509
230 | |     }
    | |_____^ not a member of trait `FlowActionState`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:273)

```text
error[E0407]: method `operation` is not a member of trait `FlowActionState`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/📦️packages/🦀️rust/../../🗒️catalogue-ports-and-evaluation/🦀️.rs:273:5
    |
273 | /     fn operation(&self) -> u16 {
274 | |         2_510
275 | |     }
    | |_____^ not a member of trait `FlowActionState`
```
