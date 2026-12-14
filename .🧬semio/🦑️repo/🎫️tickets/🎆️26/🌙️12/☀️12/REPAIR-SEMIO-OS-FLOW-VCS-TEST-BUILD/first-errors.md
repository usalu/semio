# 🩹 First Errors of `semio-os-flow-vcs` (tests)

Workspace `Cargo.toml`, revision `tree-20261212T1200`, checked on g1-server at 2026-12-12T19:11:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/📦️packages/🦀️rust/../../🧪️tests/🔬️flow-canonical/🦀️.rs:17)

```text
error[E0004]: non-exhaustive patterns: `ArtifactCanonicalJsonText::Octets(_)` not covered
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/📦️packages/🦀️rust/../../🧪️tests/🔬️flow-canonical/🦀️.rs:17:77
   |
17 | ...fields.map(|(key, value)| (match key { ArtifactCanonicalJsonText::Contiguous(key) => key.to_string(), ArtifactCanonicalJsonText::...
   |                                     ^^^ pattern `ArtifactCanonicalJsonText::Octets(_)` not covered
   |
note: `ArtifactCanonicalJsonText<'_>` defined here
  --> 🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/📦️packages/🦀️rust/../../🔤️text/🦀️.rs:5:1
   |
 5 | pub enum ArtifactCanonicalJsonText<'a> {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
 8 |     Octets(ArtifactCanonicalOctetSource<'a>),
   |     ------ not covered
   = note: the matched value is of type `ArtifactCanonicalJsonText<'_>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
17 |         V::Object(fields) => Value::Object(fields.map(|(key, value)| (match key { ArtifactCanonicalJsonText::Contiguous(key) => key.to_string(), ArtifactCanonicalJsonText::Native(_) => panic!("flow keys are contiguous"), ArtifactCanonicalJsonText::Octets(_) => todo!() }, render(value))).collect()),
   |                                                                                                                                                                                                                            +++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/📦️packages/🦀️rust/../../🧪️tests/🔬️flow-canonical/🦀️.rs:31)

```text
error[E0004]: non-exhaustive patterns: `ArtifactCanonicalJsonText::Octets(_)` not covered
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/📦️packages/🦀️rust/../../🧪️tests/🔬️flow-canonical/🦀️.rs:31:29
   |
31 | ...       let key = match source.canonical_json_key(path, index).expect("indexed canonical key") { ArtifactCanonicalJsonText::Contig...
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ pattern `ArtifactCanonicalJsonText::Octets(_)` not covered
   |
note: `ArtifactCanonicalJsonText<'_>` defined here
  --> 🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/📦️packages/🦀️rust/../../🔤️text/🦀️.rs:5:1
   |
 5 | pub enum ArtifactCanonicalJsonText<'a> {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
 8 |     Octets(ArtifactCanonicalOctetSource<'a>),
   |     ------ not covered
   = note: the matched value is of type `ArtifactCanonicalJsonText<'_>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
31 |             let key = match source.canonical_json_key(path, index).expect("indexed canonical key") { ArtifactCanonicalJsonText::Contiguous(key) => key.to_string(), ArtifactCanonicalJsonText::Native(_) => panic!("flow keys are contiguous"), ArtifactCanonicalJsonText::Octets(_) => todo!() };
   |                                                                                                                                                                                                                                               +++++++++++++++++++++++++++++++++++++++++++++++++
```
