# 🩹 First Errors of `semio-os-store-sync-native` (tests)

Workspace `Cargo.toml`, revision `tree-20261224T0000`, checked on g1-m10 at 2026-12-24T05:00:04Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-folder -p semio-os-store-sync-native -p semio-os-store-sync-tests-3 -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🫥️actor-payloads/🦀️.rs:6)

```text
error[E0432]: unresolved import `semio_os_spr::payload_reference`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🫥️actor-payloads/🦀️.rs:6:19
  |
6 | use semio_os_spr::payload_reference::{payload_reference, reference_payloads, restore_payload, PayloadReference, PAYLOAD_SLOTS};
  |                   ^^^^^^^^^^^^^^^^^ could not find `payload_reference` in `semio_os_spr`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:40)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:40:46
   |
40 |             let hash = document_archive_hash(&stored);
   |                        --------------------- ^^^^^^^ expected `&[u8]`, found `&()`
   |                        |
   |                        arguments to this function are incorrect
   |
   = note: expected reference `&[u8]`
              found reference `&()`
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs:107:7
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🫥️actor-payloads/🦀️.rs:6)

```text
error[E0432]: unresolved import `semio_os_spr::payload_reference`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🫥️actor-payloads/🦀️.rs:6:19
  |
6 | use semio_os_spr::payload_reference::{payload_reference, reference_payloads, restore_payload, PayloadReference, PAYLOAD_SLOTS};
  |                   ^^^^^^^^^^^^^^^^^ could not find `payload_reference` in `semio_os_spr`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:40)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:40:46
   |
40 |             let hash = document_archive_hash(&stored);
   |                        --------------------- ^^^^^^^ expected `&[u8]`, found `&()`
   |                        |
   |                        arguments to this function are incorrect
   |
   = note: expected reference `&[u8]`
              found reference `&()`
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs:107:7
```
