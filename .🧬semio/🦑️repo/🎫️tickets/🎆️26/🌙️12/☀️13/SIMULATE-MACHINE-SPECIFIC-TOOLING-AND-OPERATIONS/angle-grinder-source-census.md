# Angle grinder candidate source census

The repository Rust-source closure analyzer evaluated the 59-path staged composite against both `wasm32-wasip2` and macOS AArch64 cfg sets. The observed counts were identical for those cfg sets. These are source closures, not a Cargo compile or peak-memory measurement.

| Owner | Bytes | Active lines | Files |
| --- | ---: | ---: | ---: |
| Inference | 256,178 | 3,452 | 14 |
| Model | 230,918 | 2,098 | 14 |
| Artifact sources | 217,679 | 5 | 6 |
| Snapshot sources | 233,589 | 8 | 6 |
| Machine planning after split | 155,991 | 2,419 | 25 |
| New cut planning | 37,167 | 628 | 9 |
| Editor | 216,094 | 2,565 | 8 |
| Modes | 182,295 | 2,310 | 14 |
| Panels | 154,165 | 1,830 | 6 |
| SQLite recipe projection | 39,985 | 276 | 1 |

The new lower cut-planning crate mounts six existing independent cutter modules plus the new grinder source by path and reexports each module through machine-planning. It adds no runtime dependencies. The palletizer remains under machine-planning. Existing machine-planning tests retain their module paths. On the specified build root, `cargoCompilerOutputPathsV1` produced maximum paths of 206 bytes for `debug` and 210 for `prototype`, both below 256. The staged Cargo manifests and locks are syntactically checked but have not been built. Source changes by other contributors require a fresh preflight and census.
