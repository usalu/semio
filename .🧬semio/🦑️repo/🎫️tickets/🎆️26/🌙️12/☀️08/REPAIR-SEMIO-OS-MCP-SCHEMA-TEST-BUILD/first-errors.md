# 🩹 First Errors of `semio-os-mcp-schema` (tests)

Workspace `Cargo.toml`, revision `tree-20261224T1200`, checked on g1-m07 at 2026-12-24T15:16:17Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-os-mcp-guest-document-codec -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239)

```text
error[E0277]: expected an `FnMut()` closure, found `&std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239:78
    |
239 |             let stamp = composition_content_stamp(artifact_id, &pack, &spr, &children, || false).unwrap();
    |                         -------------------------                            ^^^^^^^^ expected an `FnMut()` closure, found `&std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>`
    |                         |
    |                         required by a bound introduced by this call
    |
    = help: the trait `Fn()` is not implemented for `std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>`
    = note: wrap the `&std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>` in a closure with no arguments: `|| { /* code */ }`
    = note: required for `&std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>` to implement `FnMut()`
note: required by a bound in `artifact_tool_schemas::composition_content_stamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:48:118
    |
 48 | ...c<u8>)], mut cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    |                                 ^^^^^^^^^^^^^^^ required by this bound in `composition_content_stamp`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239)

```text
error[E0277]: expected an `FnOnce()` closure, found `std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239:77
    |
239 |             let stamp = composition_content_stamp(artifact_id, &pack, &spr, &children, || false).unwrap();
    |                         -------------------------                           ^^^^^^^^^ expected an `FnOnce()` closure, found `std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>`
    |                         |
    |                         required by a bound introduced by this call
    |
    = help: the trait `FnOnce()` is not implemented for `std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>`
    = note: wrap the `std::vec::Vec<(std::string::String, std::vec::Vec<u8>)>` in a closure with no arguments: `|| { /* code */ }`
note: required by a bound in `artifact_tool_schemas::composition_content_stamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:48:129
    |
 48 | ...)], mut cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    |                                       ^^^^ required by this bound in `composition_content_stamp`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239)

```text
error[E0061]: this function takes 4 arguments but 5 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239:25
    |
239 |             let stamp = composition_content_stamp(artifact_id, &pack, &spr, &children, || false).unwrap();
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^^                                      -------- unexpected argument #5 of type `{closure@🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239:88: 239:90}`
    |
note: expected `&[(String, Vec<u8>)]`, found `&Vec<u8>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:239:71
    |
239 |             let stamp = composition_content_stamp(artifact_id, &pack, &spr, &children, || false).unwrap();
    |                                                                       ^^^^
    = note: expected reference `&[(std::string::String, std::vec::Vec<u8>)]`
               found reference `&std::vec::Vec<u8>`
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:48:8
    |
 48 | pub fn composition_content_stamp(artifact_id: &str, pack: &[u8], children: &[(String, Vec<u8>)], mut cancelled: impl FnMut() -> boo...
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^                                 ------------------------------
help: remove the extra argument
    |
239 -             let stamp = composition_content_stamp(artifact_id, &pack, &spr, &children, || false).unwrap();
239 +             let stamp = composition_content_stamp(artifact_id, &pack, /* &[(std::string::String, std::vec::Vec<u8>)] */, &children).unwrap();
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:242)

```text
error[E0277]: expected an `FnMut()` closure, found `&std::vec::Vec<u8>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:242:86
    |
242 |                 assert_eq!(Some(&stamp), snapshot_content_stamp(artifact_id, &pack, &spr, || false).as_ref());
    |                                          ----------------------                      ^^^ expected an `FnMut()` closure, found `&std::vec::Vec<u8>`
    |                                          |
    |                                          required by a bound introduced by this call
    |
    = help: the trait `Fn()` is not implemented for `std::vec::Vec<u8>`
    = note: wrap the `&std::vec::Vec<u8>` in a closure with no arguments: `|| { /* code */ }`
    = note: required for `&std::vec::Vec<u8>` to implement `FnMut()`
note: required by a bound in `artifact_tool_schemas::snapshot_content_stamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:42:79
    |
 42 | pub fn snapshot_content_stamp(artifact_id: &str, pack: &[u8], cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    |                                                                               ^^^^^^^^^^^^^^^ required by this bound in `snapshot_content_stamp`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:242)

```text
error[E0277]: expected an `FnOnce()` closure, found `std::vec::Vec<u8>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:242:85
    |
242 |                 assert_eq!(Some(&stamp), snapshot_content_stamp(artifact_id, &pack, &spr, || false).as_ref());
    |                                          ----------------------                     ^^^^ expected an `FnOnce()` closure, found `std::vec::Vec<u8>`
    |                                          |
    |                                          required by a bound introduced by this call
    |
    = help: the trait `FnOnce()` is not implemented for `std::vec::Vec<u8>`
    = note: wrap the `std::vec::Vec<u8>` in a closure with no arguments: `|| { /* code */ }`
note: required by a bound in `artifact_tool_schemas::snapshot_content_stamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:42:90
    |
 42 | pub fn snapshot_content_stamp(artifact_id: &str, pack: &[u8], cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    |                                                                                          ^^^^ required by this bound in `snapshot_content_stamp`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:242)

```text
error[E0061]: this function takes 3 arguments but 4 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:242:42
    |
242 |                 assert_eq!(Some(&stamp), snapshot_content_stamp(artifact_id, &pack, &spr, || false).as_ref());
    |                                          ^^^^^^^^^^^^^^^^^^^^^^                           -------- unexpected argument #4 of type `{closure@🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:242:91: 242:93}`
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:42:8
    |
 42 | pub fn snapshot_content_stamp(artifact_id: &str, pack: &[u8], cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    |        ^^^^^^^^^^^^^^^^^^^^^^
help: remove the extra argument
    |
242 -                 assert_eq!(Some(&stamp), snapshot_content_stamp(artifact_id, &pack, &spr, || false).as_ref());
242 +                 assert_eq!(Some(&stamp), snapshot_content_stamp(artifact_id, &pack, &spr).as_ref());
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:254)

```text
error[E0277]: expected an `FnMut()` closure, found `&std::vec::Vec<u8>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:254:93
    |
254 |             let stamp = snapshot_content_stamp(row["artifactId"].as_str().unwrap(), &pack, &spr, || false).unwrap();
    |                         ---------------------- required by a bound introduced by this call  ^^^ expected an `FnMut()` closure, found `&std::vec::Vec<u8>`
    |
    = help: the trait `Fn()` is not implemented for `std::vec::Vec<u8>`
    = note: wrap the `&std::vec::Vec<u8>` in a closure with no arguments: `|| { /* code */ }`
    = note: required for `&std::vec::Vec<u8>` to implement `FnMut()`
note: required by a bound in `artifact_tool_schemas::snapshot_content_stamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:42:79
    |
 42 | pub fn snapshot_content_stamp(artifact_id: &str, pack: &[u8], cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    |                                                                               ^^^^^^^^^^^^^^^ required by this bound in `snapshot_content_stamp`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:254)

```text
error[E0277]: expected an `FnOnce()` closure, found `std::vec::Vec<u8>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:254:92
    |
254 |             let stamp = snapshot_content_stamp(row["artifactId"].as_str().unwrap(), &pack, &spr, || false).unwrap();
    |                         ---------------------- required by a bound introduced by this call ^^^^ expected an `FnOnce()` closure, found `std::vec::Vec<u8>`
    |
    = help: the trait `FnOnce()` is not implemented for `std::vec::Vec<u8>`
    = note: wrap the `std::vec::Vec<u8>` in a closure with no arguments: `|| { /* code */ }`
note: required by a bound in `artifact_tool_schemas::snapshot_content_stamp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/../🧬️schema/📄️artifact-tool-schemas/🦀️.rs:42:90
    |
 42 | pub fn snapshot_content_stamp(artifact_id: &str, pack: &[u8], cancelled: impl FnMut() -> bool) -> Option<SnapshotContentStamp> {
    |                                                                                          ^^^^ required by this bound in `snapshot_content_stamp`
```
