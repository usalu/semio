# 🩹 First Errors of `semio-os-store-sync-tests-3` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m20 at 2026-12-24T09:41:37Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-folder -p semio-os-store-sync-native -p semio-os-store-sync-tests-3 -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍩️bin-3/../../🖥️native/🧪️tests/🫥️payload-reference/🦀️.rs:77)

```text
error[E0599]: no method named `read_exact` found for struct `std::io::BufReader<R>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍩️bin-3/../../🖥️native/🧪️tests/🫥️payload-reference/🦀️.rs:77:20
    |
 77 |             reader.read_exact(&mut body).unwrap();
    |                    ^^^^^^^^^^ method not found in `std::io::BufReader<std::net::TcpStream>`
    |
   ::: /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/io/read.rs:393:8
    |
393 |     fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
    |        ---------- the method is available for `std::io::BufReader<std::net::TcpStream>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Read` which provides `read_exact` is implemented but not in scope; perhaps you want to import it
    |
  5 + use std::io::Read;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍩️bin-3/../../🖥️native/🧪️tests/🫥️payload-reference/🦀️.rs:146)

```text
error[E0599]: no variant, associated function, or constant named `decode_op` found for enum `BackboneMessage` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍩️bin-3/../../🖥️native/🧪️tests/🫥️payload-reference/🦀️.rs:146:84
    |
146 |             if let Ok(BackboneMessage::Mutations { envelopes }) = BackboneMessage::decode_op(&message) {
    |                                                                                    ^^^^^^^^^ variant, associated function, or constant not found in `BackboneMessage`
    |
note: if you're trying to build a new `BackboneMessage`, consider using `BackboneMessage::from_envelopes` which returns `BackboneMessage`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/🦀️.rs:74:4
    = help: items from traits can only be used if the trait is in scope
help: there is a method `encode_op` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:18:4
help: trait `OpBinary` which provides `decode_op` is implemented but not in scope; perhaps you want to import it
    |
  5 + use semio_os_spr::OpBinary;
    |
```
