# Native Broker Archive Custody

The q4 and q6 terminal Cargo rows independently name matching release archives for the two direct dependencies of the native broker test. The q4 lane is `q2c399d` and the q6 lane is `qfeac0c`. Read-only terminal inspection ran in `20261216T125026140Z-16621-97mr1o`. No retired lane was opened.

The authored unit-cache reader `readLookupsV1` paired the two historical lanes with identical local action keys and `newestEntryV1` validated each entry against the authored schema in `20261216T125045360Z-17064-z1tcjx`. The authored CAS layout `casRootV1` and `casObjectPathV1` then located the referenced objects. The filesystem owner performed bounded no-follow descriptor reads, confirming the expected SHA-256 and length against all six output rows in `20261216T125106079Z-17380-e7jnd1`.

| Compiler link member | Unit key | SHA-256 | Bytes |
| --- | --- | --- | ---: |
| `libsemio_framework_capacity_run_request-c1836ef30b7b88e8.rlib` | `2161e81b4da9b2fd78681bba1c46921b39ed959094a295c86c3a15a41cca15ef` | `aab425dd9136e70eadc8925930d0e67484c30da78ce6ad82690525d8be1a2078` | 1,201,720 |
| `libsemio_framework_repo_cargo_growth-fb2d4939a274943e.rlib` | `8a820afe0c137f2431c4ef6d46ee510ac56b09c8d1224a4eacf504681e1dcceb` | `6c06c4441c3f84d0352e6e5e42dda438de13470ba29bf7832485efacd18a466f` | 784,848 |
| `libsemio_framework_capacity_growth_client-66b02bba30532fc7.rlib` | `e81a12baca454e04c454d0c6e6a28074266c1ffba82594a5b0057e02c30b5d71` | `cd39028241617d01443be4acdf1d72bbcebaf45e7a343d909843f1d130a2c4f2` | 640,488 |

The two authenticated root sidecars enumerate 101 and 102 exact Rust dependency identities. The q6 capsule covers their common managed closure except for the following four members. The sidecar SVH matched the canonical capacity growth client sidecar and its three output objects in `20261216T125232475Z-18926-fuwnkt`. For the remaining three, the observed history keys were absent from both schema-valid canonical and spilled entries in `20261216T125242331Z-19128-8ei2s3` and `20261216T125327378Z-20194-verhg0`. The missing receipts prevent an exact link using this archive set. No test binaries or partial copies were produced.

- `semio_framework_capacity_schema-ca2c918f70936010` with SVH `75b802c35b54f21bd9c2317d784c0ce0`.
- `semio_framework_toml_syntax-290e1610920b5e0a` with SVH `df421c50f4273a07dc9aafd09057a746`.
- `semio_framework_capacity_growth_client-66b02bba30532fc7` with SVH `411e57a166e50ee77d75e9daa7501880`.
- `semio_framework_store_gate-9ee0e703d6096d62` with SVH `2e5ae254cffb2b00ba72965e57632c56`.
