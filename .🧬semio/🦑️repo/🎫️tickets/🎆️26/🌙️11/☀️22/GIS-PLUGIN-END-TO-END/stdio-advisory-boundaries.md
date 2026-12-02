# Stdio Advisory Source Boundaries

A sequential live scan of 60 local Stdio package manifests whose names include XLSX, OPC, XML or model used `readRustSourceClosureV1` with baseline `wasm32-unknown-unknown` cfg and no feature flags. It found no closure over the generic 262,144-byte, 32-file or 4,000-active-line limits and no scanner errors.

The narrowest observed margins were:

| Package | Bytes | Files | Active lines |
| --- | ---: | ---: | ---: |
| XLSX base mutations | 257,982 | 32 | 3,658 |
| XLSX base inferences | 234,585 | 26 | 3,509 |
| IFC4 model | 229,652 | 31 | 3,200 |

XLSX base mutations has 4,162 bytes, zero files and 342 active lines of generic headroom. These observations are advisory: the scan does not establish current Cargo graph reachability, order, package-specific limits, actual compiler flags or enabled features. Files were read live and may have moved during observation. Full results are in generated `stdio-advisory.json`, with executable input `stdio-advisory-scan.ts`. No Cargo, graph or compiler process was started.
