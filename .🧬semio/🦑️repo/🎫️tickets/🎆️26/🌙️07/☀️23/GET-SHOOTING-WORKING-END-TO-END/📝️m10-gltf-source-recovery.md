# Authenticated glTF source recovery

Authenticated `g1-m10` listings established the two missing Hub roots each contain only `🦀️.rs` and `📦️packages/🦀️rust/Cargo.toml`. The two manifests have exactly the direct dependency names in the existing live Hub lock; their workspace and path dependencies are declared and the path manifests exist (`20261227T064212737Z-62369-hsy68h`). The adjacent live Hub mesh and stdio roots match the peer byte-for-byte (`20261227T064032776Z-59388-6cmbl3`, `20261227T064108449Z-60229-dk0i2u`). Four absent files were created exclusively and verified in `20261227T065137954Z-90241-oqpmcm`:

| Root | File | SHA-256 |
|---|---|---|
| Hub `🧩️extensions/🔺️mesh/🧩️gltf-prototype` | `📦️packages/🦀️rust/Cargo.toml` | `06bbe1264bd761345a28bc93f2e93ae655224a39d8632c39e5c87dff82fc0a31` |
| Same | `🦀️.rs` | `a380335295cf9906a933074e973cf7e7bdadb1ba0f95d1db51b684ca2853831d` |
| Hub `🧩️gltf-owner` | `📦️packages/🦀️rust/Cargo.toml` | `04b4f7011676071a4b011be5596b9e492318bfd58a3768ffb53761c032373951` |
| Same | `🦀️.rs` | `9763ea8dd7af27e987332c9766b689d2f3b89f10fa42ec27502f91a495f7a1dd` |

The authenticated peer also had the complete Draco decoder, declared by live glTF Cargo metadata and both existing locks. Its root module names the four decoder modules and test module; the package wrapper and all three fixture files were present. The live glTF I/O source importing this decoder matches the peer SHA-256. Eight absent Rust/manifest files were created exclusively; the three fixtures had independently appeared locally and already matched, so they were left untouched (`20261227T065120134Z-88436-7m4rs0`). All paths are under 256 characters. The complete peer roster and SHA-256 values, relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🐉️draco`, are:

| File | SHA-256 |
|---|---|
| `🦀️.rs` | `6ec2b0d8d0e65df69e9a71d7289c0c53c067ac837dd38b18f4af7ecd7f95c6c3` |
| `📦️packages/🦀️rust/Cargo.toml` | `69dc568964094c820911184c00f56b993ca3c4ead4e2060780e61cf02dfe7d39` |
| `📦️packages/🦀️rust/🦀️.rs` | `5f05f949762f64add47e7ffe81299f59f2f9af8dc25d33ed096afc6c1562da7e` |
| `🔮️prediction/🦀️.rs` | `de2104cbf24e4f734e94ca4aabf2056d06f1ec012b410c6f35e6afde612ae53f` |
| `🕸️connectivity/🦀️.rs` | `f7430dec37503af987d212071065d0d1d1f1afb3ba0664cca284ea456ff56285` |
| `🧮️entropy/🦀️.rs` | `36480e7987b306e8c0c1fc82f2eb440524bd32d6a73036b9983a8b90f930f946` |
| `🧱️attributes/🦀️.rs` | `834224ad4c8d3bd3c7b18a17743fd4ca9137a3dfe1651567018800b8d6019a0a` |
| `🧪️tests/🔬️unit/🦀️.rs` | `9e631417ce432ce0c9b39e56172e1d43808517167b1f3c8da1a00f1331d71fbf` |
| `🧪️tests/🧫️fixtures/draco.json` | `ccd29b3367de291547683af2161b55e794647ec91e67f3ff70f7c7de977f7f8d` |
| `🧪️tests/🧫️fixtures/sizes.json` | `11057361b8bb372c08fe45850d44226447b20e177e885e91eaab1871b23b5102` |
| `🧪️tests/🧫️fixtures/types.json` | `79fe5277c6d3e64e6819ec4dc0e1417d8821fd60571f598f536891accf8cd600` |

An independent Python readback checked all 15 hashes, parsed the three fixture JSON and three Cargo manifests, and resolved all three library paths (`20261227T065157133Z-92237-8uhdxm`). No compiler or browser test was run. The peer glTF workspace manifest differs from live: live omitted viewer and examples even though the surviving editor still requires them; that separate active source drift was not changed or claimed fixed.
