# GIS transfer crate recovery for CAD release

The Hub Cargo graph stopped on missing `semio-s-artifact-gis-gismap-gis2d-transfer` in run `20261228T020622819Z-86570-lxy8id`. Its live GIS editor wrapper re-exported the transfer crate, and the Gismap Cargo workspace listed the missing member. Retained local snapshots had the earlier monolithic implementation. Peer `g1-m07` held the current split, and its editor wrapper and existing exchange test hashes matched live.

Verified and created these previously absent files under the GIS Map editor's `🎮️commands/🔁️transfer` subtree. Creation used exclusive writes, with source digests checked before writing. Run `20261228T040006365Z-12337-g8azbq`.

| Path | SHA-256 |
| --- | --- |
| `📦️packages/🦀️rust/Cargo.toml` | `4d159647bbc0ba634d0c6d168f8cd4e06e2f7cd0c50c1aa96a8852e1394e7aad` |
| `📦️packages/🦀️rust/🦀️.rs` | `8c8464a8d0de0eb76493bfee9cf2fd4ffb0af9bbe67636b4fc3d6787df4b55bb` |
| `📚️exchange/🦀️.rs` | `bbcdcded6202980df1738c98039f9bddc56ad9c064d83a6690b52a94b3a80ecb` |
| `🧪️app/🦀️.rs` | `a01f0ac2c6fa7ee3a70720f9c7979b2735b81468b620a2e56f00d55cacf32c32` |

The restored exchange source implements real file and clipboard transfers. The editor's separate retained export wrapper remains intact. Every direct Cargo path resolves to the declared package, the owner workspace lists the crate, and all restored Rust literal includes resolve. Tree-sitter parsed the restored sources, existing test and editor wrapper in `20261228T040150133Z-17440-s5zgvq`.

The transfer package has 16 normal dependencies and one dev dependency, `serde_json`. The current Gismap standalone lock already covered all 17 and its GIS editor edge. The GIS bridge received the transfer package row and its editor edge. The Hub and GIS Terrain lock rows had been added concurrently, and this pass removed the dev-only edge from those downstream transfer rows. The scoped change verified stable unrelated rows and exact direct dependency sets in `20261228T040136771Z-16766-3yhs88`.

The release must capture these files in a fresh source cut. A subsequent Hub retry had already identified a separate missing GIS Terrain snapshot package, which has its own recovery owner.

The focused GIS transfer Vitest invocation passed 18 tests across three files in `20261228T040155587Z-17690-67hfrw`. The neutral exchange fixture is checked through Ajv, d3-dsv and the jsdom XML parser. No Cargo build was started by this recovery.
