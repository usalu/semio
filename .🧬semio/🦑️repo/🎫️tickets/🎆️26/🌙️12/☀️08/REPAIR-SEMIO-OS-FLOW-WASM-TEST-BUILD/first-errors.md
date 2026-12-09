# 🩹 First Errors of `semio-os-flow-wasm` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m04 at 2026-12-08T18:01:39Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:288)

```text
error: type `FlowSession<MockDomain>` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:288:35
    |
288 |         let FlowResource::Session(owner) = bridge.resources.get(session).unwrap() else { panic!("session owner") };
    |                                   ^^^^^ private type
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:289)

```text
error: type `FlowSession<MockDomain>` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:289:22
    |
289 |         let domain = owner.borrow().domain.clone();
    |                      ^^^^^^^^^^^^^^ private type
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:362)

```text
error: type `FlowSession<MockDomain>` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:362:31
    |
362 |     let FlowResource::Session(owner) = bridge.resources.get(session).unwrap() else { panic!("session owner") };
    |                               ^^^^^ private type
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:363)

```text
error: type `FlowSession<MockDomain>` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:363:18
    |
363 |     let domain = owner.borrow().domain.clone();
    |                  ^^^^^^^^^^^^^^ private type
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:451)

```text
error: type `FlowSession<MockDomain>` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:451:31
    |
451 |     let FlowResource::Session(owner) = bridge.resources.get(session).unwrap() else { panic!("session") };
    |                               ^^^^^ private type
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:452)

```text
error: type `FlowSession<MockDomain>` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️protocol-unit/🦀️.rs:452:18
    |
452 |     let domain = owner.borrow().domain.clone();
    |                  ^^^^^^^^^^^^^^ private type
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️component-domain-laws/🦀️.rs:132)

```text
error: type `RetainedMessage` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️component-domain-laws/🦀️.rs:132:24
    |
132 |         let expected = RETAINED.with(|retained| retained.borrow().as_ref().unwrap().bytes.clone());
    |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️component-domain-laws/🦀️.rs:135)

```text
error: type `RetainedMessage` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/../../🧪️tests/🔬️component-domain-laws/🦀️.rs:135:9
    |
135 |         RETAINED.with(|retained| assert_eq!(retained.borrow().as_ref().unwrap().bytes, expected));
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```
