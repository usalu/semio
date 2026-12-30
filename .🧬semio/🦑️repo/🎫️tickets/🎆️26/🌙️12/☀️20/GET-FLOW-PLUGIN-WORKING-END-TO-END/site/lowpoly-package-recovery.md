# Lowpoly package recovery

Two live workspace-member manifests and their library roots were absent. Fleet peers g1-m20 and g1-server independently supplied identical bytes. The exact files were created with exclusive guards in run 20261227T120930731Z-1537-2g6t4k, under `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations`:

- `🖌️paint-content/📦️packages/🦀️rust/Cargo.toml`: SHA-256 fc294885f512e43080bd41e759e428bb1f175a71eb1b704a55fa40baac829dd8.
- `🖌️paint-content/🦀️.rs`: e721c3d67f1c46ddd3eff6ac7885747b5d9a79b8c7bbbe42eb4c611b27942460.
- `👥️groups/📦️packages/🦀️rust/Cargo.toml`: b936bb7de9b51bf496f358cd6034619f41df6177e0bb32a1528f452d2f62aef1.
- `👥️groups/🦀️.rs`: 071443a18f91012679c7c4dccb89e6062855e875e002a958423559799721b418.

The two explicitly declared test roots were also absent locally and on g1-m20, g1-server, g1-m08 and g1-m10. They were newly authored, not recovered: `🖌️paint-content/🧪️tests/🦀️.rs` includes the existing edit-paint-layer neutral mutation fixture; `👥️groups/🧪️tests/🦀️.rs` includes the existing create-group fixture. This follows the neighboring paint and objects integration-test aggregator convention and does not remove test targets. The shared leaf tests exercise the umbrella mutation and law implementation; these aggregators do not independently prove the new group reexports.

Python tomllib verified both manifest library/test root paths exist (20261227T121026716Z-7548-84ftdi). A separate minimal Cargo metadata fixture showed metadata accepts an explicit absent test path (20261227T120904599Z-98546-zf71i2), but does not establish this repo’s actual build or test behavior. No Cargo compilation or mutation tests were run while the POC owner was active; they remain to be verified.
