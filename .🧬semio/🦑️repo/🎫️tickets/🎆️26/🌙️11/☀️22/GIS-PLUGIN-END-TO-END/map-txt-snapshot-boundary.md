# Map TXT Snapshot Dependency Boundary

The Map UTF-8 import and export adapters now import `semio_s_artifact_stdio_txt_schema::TxtSnapshot`. The full TXT artifact previously reexported that same schema snapshot, so this preserves the concrete type; the two adapter bodies are byte-identical apart from the crate path. The Map mutations carve now directly requires the schema crate. Three other Map crates had unused full-TXT dependencies and no direct TXT source references; their edges were removed.

All six owner locks that had Map-to-full-TXT edges were updated. Map and GIS services locks no longer reach four TXT runtime packages through any workspace member and those orphan blocks were removed. GIS bridge, Terrain, fixture-sweep and Hub retain full TXT for their other consumers. Independent Python `tomllib` checked all six lockfiles, all package-name references, every Map owner edge, Map root lock reachability and the Hub catalog→TXT→TXT-runtime path. The existing Map and TXT schema source reexports establish the exact type identity. A fresh managed compile and `--locked` resolution remain necessary; none was run here.

## Changed Files And SHA-256

- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml` — SHA-256 `40819bfbe30ad3ed5b1f6b5b576df0a9535101581c9cfbe9bd3485f68c1ff71e`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/📦️packages/🦀️rust/Cargo.toml` — SHA-256 `36e1a40f33b2c14c03824ea9bf6c0bebac756f111a7c9c5e9250d86be45e6bf2`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` — SHA-256 `c506779ca9e0ef28965aac2c9a95fab110eb1e04486d7921c09ba8da0b93f890`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/Cargo.toml` — SHA-256 `2158ab2e8e013dfde137773cfa5de00c50fedb8e304c9e8f0ac49efe8435dc19`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` — SHA-256 `fa58ddfda3f6399202fdf33c5d4d2c369549398d8b90774a4ea5cb44b1827a77`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs` — SHA-256 `ddca1d0459d78154e96301b2ec509f4c89d11bd2c5ababd8caa2c6cd9c010fc9`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs` — SHA-256 `161917f686b51fb60fc4304e8837027b81b91a27308b0fff99a3024ca1e125a9`
- `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` — SHA-256 `21ad1ea74c2fa53b7adab3f17d340ab72dd9bb4953bca432de8c5cb4a862dfe3`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` — SHA-256 `561f4d585ecc2d431bd7dc858545df558173ccdccbbdafb391e9d11a2d75c72c`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` — SHA-256 `79ac51db05af5be839fcaa082578bd15197c534db36558f9d9ddd4c470e2d8d4`
- `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` — SHA-256 `322eda54cdc81d207e77e9b7e6a43107f1151110e26ac914658d8f5b1c23e5d0`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock` — SHA-256 `818db74170b9f3fa9b38b31933277c7b3410ab1158b967988c35f4aa53f5732d`
- `🌎️hub/Cargo.lock` — SHA-256 `111807a240f1b67144a509416fa722fdb10b86f406e1e406ab996591f5326947`
