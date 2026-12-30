# WASI source risk scan

Read-only current-source scans through `readRustSourceClosureV1` and `rustSourceCountsV1`, with `limitsCfgSetsV1` wasm32 WASI p2 cfg, default manifest features and library entries, found no boundary breach in these five units:

| Package | Bytes | Active lines | Files |
|---|---:|---:|---:|
| semio-plugin-instance-app | 262041 | 3391 | 13 |
| semio-os-channel | 241720 | 3991 | 21 |
| semio-framework-replication-history | 260353 | 2822 | 16 |
| semio-plugin-decl-surface | 257466 | 3569 | 10 |
| semio-framework-3d-brep-tessellation | 202266 | 3969 | 12 |

Their default boundary is 262144 bytes, 4000 active lines and 32 files. Compiler-generated references were deferred. This samples a changing live tree, not an atomic source cut, and uses default features and the scanner WASI cfg; exact Cargo units with other features or cfg may differ. No build or source edit was performed. Run `20261229T175018024Z-52145-ry0l5f`.
