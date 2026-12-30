# WFC repaired leaves on worker replicas

Read-only fleet mesh `read` observations at 2026-12-28 20:15 UTC (runs `20261228T201542164Z-45378-fgbtc1`, `20261228T201541962Z-45377-ibjhoy`, `20261228T201542187Z-45379-vzyvdk`; repeated `20261228T201557967Z-45813-k3agw3`, `20261228T201557976Z-45814-sphyga`, `20261228T201557967Z-45812-a7cuaw`). All three peers g1-m18, g1-m21 and g1-m22 returned the same results for the three exact paths below. The hashes for peer values are those returned by the registered mesh read; live values were computed locally by SHA-256.

| Leaf, relative to `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/` | Live SHA-256 | Each peer |
| --- | --- | --- |
| `🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️raster/🧵️mounted/🦀️.rs` | `c8a02418cb2a1dd7eca25bab39cb4b2e62b115db02f21a538b8dc17c4fe6f8bd` | missing |
| `◻️2d/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml` | `499be75eb473834ccbc7c3014f7ebb3df2aff3aab13fcbb40f283b92a0bf6cd3` | `ef540fde9293ca8c949483935a5a965a074351a9b165d56ed4e43446a3e352f6` |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml` | `b3c98f682b193ee0853e582e485e80682f441d0bfe2a4895b62ef75180527340` | `10d2b8bb327d922359296f496f5e7a89190b12f72da5532f3ed14dd84dd414b5` |

These observations do not establish worker readiness, whole-replica freshness, the source used by any dispatched job, or complete closure. The ordinary typed fleet action owns its own source transfer, pin validation and checkout admission. No builds, source edits, or lease changes were performed.
