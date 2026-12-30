# Draw, Pixels and UI Rust source recovery

Recovered 13 production modules, eight test modules and five JSON fixtures from g1-m10. Both g1-m10 and g1-m16 matched the existing upstream caller; g1-m16 absence of a target was allowed, but conflicting target bytes or existing differing local files were refused. For test companions the immediately owning recovered file was additionally checked against g1-m10; g1-m16 either matched it or explicitly lacked it. Recovered JSON fixtures parse.

The repository Rust source-closure evaluator ran against all eight affected crate entrypoints with wasm32-wasip2 and aarch64-apple-darwin cfg: 262 records, zero failures. A separate WASI `cfg(test)` closure pass also found zero missing references. This is source closure only; no compile or tests were run.

- `eb03942a28f0b77c0bde6725c8652bb7559c3db2d9bbf57a3aa5b79e93a7e9c9` `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🦀️.rs`
- `81f49c0bf1d985c4b4de5d92851eeb9652365e43b737fb8dcfc98b8905578365` `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🧪️tests/🦀️.rs`
- `72011b4053f7681ba6f204b547b94236b2b2c45dd892e8f586b2b0d9fff8c8c2` `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🧪️tests/🧫️fixtures/🔣️.json`
- `203eb62e31cf2698c6aafe8e7931cd79832664861068d421d317f6a171040d5e` `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🦀️.rs`
- `5b215859c0ee987187b4407d668b41b756f2c10df43e8215ba60a0a98cbf7d88` `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🧪️tests/🔬️unit/🦀️.rs`
- `d034b3e97440d02c1d8751a8c4b213d45b695d4ad0b4ea1196c1390505c8bc46` `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧹️row-action-sweep/🦀️.rs`
- `c05f799e76e89063441f0495d74a03527516ad47afa6812cbb489c48ce42ae60` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🖼️picture/🦀️.rs`
- `df067556fad2058b968b53d2bd9fa160ed0dd4adfa231f923b3cb9d38ac137fa` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🖼️picture/🧪️tests/🔬️unit/🦀️.rs`
- `2eb2925b59553a29a801638933b829f0823bda92acc94aa27805ed4a6518f04f` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🚧️limits/🦀️.rs`
- `6470865b3ef499e3b433ba025c75844270626d279b999d2bab6688987a1f939a` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🦀️.rs`
- `b6f1231cf6d256a252f993c4b90ef10f73eff32dbd125efd5c6e89b92b691ac4` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🧪️tests/🦀️.rs`
- `8e2d0474510c649d9ee29ba60bac494a4af2c9ce9a4ae86d0110307551a0e077` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧵️stream/🦀️.rs`
- `c36059d5f26cff90ca118ceb18350efa1a8e1eae5a787526be95c875e7fb039d` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-document/🧵️stream/🦀️.rs`
- `9086461f909ab043dac115d8ddee67c7a406784fb53fc1aa74d0c5a4e16c54fd` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🔤️text-style/🦀️.rs`
- `093af7ffd6a19a830b8fee8839165b4bbd018b8f60ea2dc47057d594e89bebc5` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🔤️text-style/🧪️tests/🦀️.rs`
- `8eafb1b7571ca4cdfdbbfbfccf02610a7605757946419a44ba1dae47d30e1caa` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🔤️text-style/🧪️tests/🧫️fixtures/🔣️.json`
- `988474d43917a4b80835c67581916e14cfcbebc1c8d7480a0732b5fe834ab6d3` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧱️place/🦀️.rs`
- `8dc5dc8eb0e15aa9aeb618dd2bce1c14869840e4cc69d61565fe91dcc6c8861c` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧱️place/🧪️tests/🔬️unit/🦀️.rs`
- `4f3a1bba09d53b9d0100bfe11ed310bf23798a46e907f19422208d1d3bb5685a` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧱️place/🧫️fixtures/🔣️.json`
- `71e0a1ca1abe52d58fd284a2901f44f7f96c9a1b4f828461a1f1c8c7d13cc20a` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔒️toggle-layer-locked/🦀️.rs`
- `d9ac82bcea04f16f9fc266c769fbe7f1a980559e6117c4dcf75809450dada359` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🚩️layer-flags/🦀️.rs`
- `c542d556e3a2ededf3f8c9063b745f410dd06d65eb785b3c619b237889fcb685` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🚩️layer-flags/🧪️tests/🔬️unit/🦀️.rs`
- `18104876571cac6ad5d0cb5530868d07ef98cfa1ae42a0e61170d94c797e42b4` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🚩️layer-flags/🧪️tests/🧫️fixtures/🔣️.json`
- `aa81ece942b8f4692bc6a83b2fc5a7f229834fbf87d457c85d0ddf141ff2dca3` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🆕️new-drawing/🦀️.rs`
- `3873ac23232d5e13813af35da9e2b42bae6d978350b0d03fc717f3025b17fc76` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🆕️new-drawing/🧪️tests/🔬️unit/🦀️.rs`
- `ea256af18d6a383da18189de86699c1c545eb3d8d6656db84bd0af29b96f5b7a` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🆕️new-drawing/🧪️tests/🧫️fixtures/🔣️.json`
