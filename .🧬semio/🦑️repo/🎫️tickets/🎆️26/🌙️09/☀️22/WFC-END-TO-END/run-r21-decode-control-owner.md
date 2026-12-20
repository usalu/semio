# Decoder retirement-control owner

Grid2D native run 20261220T181325830Z-97172-3bm7if failed with nine unresolved references to NativeRetirementDecodeControl under the native-owned crate. The canonical struct is defined by semio-framework-value-native-decoding-loan: its manifest mounts 🌱️value/🛬️decode/♻️retirement/🦀️.rs as its library. Its NativeDecodeCloseControl implementation is in sibling 🔒️close/🦀️.rs, and job and replication already use that same loan type. The separate native-decoding-retirement package is a different physical trait crate; it is not the defining type.

The eight DSL receiving files, DSL package manifest, and OS native-snapshot receiving file all match the latest observed exact-path published journal blobs. No published newer migration was found. The old paths are therefore a real cross-crate inconsistency rather than evidence for safely recovering a later source blob.

Proposed migration: add the loan dependency to the DSL receiving-owned package; reexport the exact loan type from its root and use that root binding in the seven internal submodules; switch the OS native-snapshot receiver’s three paths to its already-declared loan dependency. Update affected lock edges after checking the live manifests and lock graphs, then validate crate-level and native gates. No wrapper or duplicate type is appropriate. The semantic/lock changes remain untested and were not applied during this audit.

Latest observed journal events and current SHA-256:

- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🌳️intrinsic/🦀️.rs: 1797781240847-000000-g1-m16, f07d6312eaba4ba81f296d1db86a96d9152f6610c90c6e79c9fac67dfefa8eea, 23247 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🎁️wrapping/🦀️.rs: 1797781241463-000000-g1-m16, db791cdc8576229d9cf5063c908f6d203f89a23d2c037235a902cb679e0e47b5, 19092 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📋️persistent/🦀️.rs: 1797781241784-000000-g1-m16, d3e0375bee8993d9609abc5fafb1bca20f7f5c756ff4d4472c828f7568a952b5, 16179 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📋️vector/🦀️.rs: 1797781242671-000000-g1-m16, d8fddfe026d2a71a8c7e4c8d491e81f0e7d81474b843a6c21f1dfc15e7383f00, 10373 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📦️storage/🦀️.rs: 1797781243406-000000-g1-m16, 781eff21b00eb378a21da3d3ff4ef657b47cc635db25c8ff8b24fb1ad1e1f56d, 6961 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🔄️mapping/🦀️.rs: 1797781244260-000000-g1-m16, bfe804c2a6fbe02fa2acc69c74179c742cdbdcfb33341688863269aa8c8d0f32, 7264 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🦀️.rs: 1797781346740-000000-g1-m16, 5cb09ab7f28dbeaf916e43692d193340fcd5b69410c5df148d692edfbb5ee1f1, 3550 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🧬️contract/🦀️.rs: 1797781245534-000000-g1-m16, 37f5c548f5fad262e84d04f6e93c3793efa73b2d572d42a393a6f47f30c30227, 14094 bytes, live match true, blob verified true
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs: 1797784049736-000000-g1-m14, 7ce74d503c8459fd8d818cd3164fa9516faa994ad56b4d0229aa0956360625be, 32192 bytes, live match true, blob verified true
- 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📦️packages/🦀️rust/Cargo.toml: 1797789527777-000000-g1-server, d3ad3921af422bc93b3af8c5bd0da593593807c69f6f4eee9a77173f23a6144e, 1463 bytes, live match true, blob verified true
