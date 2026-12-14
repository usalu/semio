# 🩹 First Errors of `semio-framework-artifact-space-collection` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:32:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🗿️artifacts/🗂️collection/📦️packages/🦀️rust/../../🌲️canonical/🧪️tests/🦀️.rs:7)

```text
error[E0004]: non-exhaustive patterns: `ArtifactCanonicalJsonText::Octets(_)` not covered
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🗿️artifacts/🗂️collection/📦️packages/🦀️rust/../../🌲️canonical/🧪️tests/🦀️.rs:7:44
  |
7 | fn text(value: Text<'_>) -> String { match value { Text::Contiguous(text) => text.to_owned(), Text::Native(_) => panic!("mutation key...
  |                                            ^^^^^ pattern `ArtifactCanonicalJsonText::Octets(_)` not covered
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
7 | fn text(value: Text<'_>) -> String { match value { Text::Contiguous(text) => text.to_owned(), Text::Native(_) => panic!("mutation keys are contiguous"), ArtifactCanonicalJsonText::Octets(_) => todo!() } }
  |                                                                                                                                                        +++++++++++++++++++++++++++++++++++++++++++++++++
```
