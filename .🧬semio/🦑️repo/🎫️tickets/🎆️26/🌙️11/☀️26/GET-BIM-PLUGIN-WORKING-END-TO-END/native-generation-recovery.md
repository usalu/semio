# Native generation source recovery

The active native entrypoint referenced a missing generation broker, and the native host referenced a missing generation channel. Earlier fleet research had already found the original complete implementation on g1-m11; it later disappeared from this worktree. The peer listing still confirmed both source directories (receipt `20261227T003739513Z-90361-durart`). The authorized fleet read gate supplied the broker, Rust receiver, two schemas, channel encoder and authored test with its language-neutral fixture. Each payload length and SHA-256 matched the peer response; all relative imports were checked against this tree and the recovered batch. Files were created only when absent, preserving any concurrent different source.

The authored focused broker test passed receipt `20261227T003943504Z-94805-5in8ub` (599 assertions), including its schema and lifecycle checks. All seven files were subsequently re-read and still matched their peer hashes. The native Rust receiver was restored with its original implementation but not compiled here; no heavy build was run.

The OS dev project includes all of its own source and package roots in default graph inputs and declares the WGPU renderer package; staging inputs also name the native entrypoint. This supports broad project inference reaching native owners during a React release but does not establish the exact edge for the failed plan.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🎫️generation/🟦️.ts` — SHA-256 `1ad6f4efca1e3fca1c0c76144b75a7aa0189fa563f0ef099143e6516039d7e5b`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🎫️generation/🧪️tests/🔣️.json` — SHA-256 `b5e08adab0192cecbf79cf9e91dc694fb0e75fc822bdf24a3c6bed3aa87a49ce`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🎫️generation/🧪️tests/🟦️.test.ts` — SHA-256 `deb6b07fd1f561be68dfe667944d34f524349860e67c97a7ad0fabbe820b159a`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏛️host-base/🧬️generation-channel/🦀️.rs` — SHA-256 `56d338303c398376adc02d08a462a2b8e729482d3c5c8ac21cc182ebb2068381`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🧬️schema/📜️generation-offer.json` — SHA-256 `dec8c92afc30463806cca9373290d85f1d572ca8cd787b7533f3d376c668fd47`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🧬️schema/🔣️generation-channel.json` — SHA-256 `d462288055b30c26baecf85fdbbdd6fccf814aee789a418de2d35369e495474c`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/📋️contract/🔐️generation-channel.ts` — SHA-256 `e316586f341205c5d531f71fdf00c8a86a786f704dc61af9b3eeaa2a403349cc`
