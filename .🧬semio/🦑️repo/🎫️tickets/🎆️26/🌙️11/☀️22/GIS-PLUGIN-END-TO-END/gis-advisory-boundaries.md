# GIS Advisory Source Boundaries

A live source-only scan of 37 GIS plugin and hub composition manifests used `readRustSourceClosureV1` for normalized `wasm32-wasip2` and `aarch64-macos` cfg without features. Neither scan found a generic limit breach, and both completed without errors. The same margins were observed in both runs.

| Package | Bytes | Files | Active lines |
| --- | ---: | ---: | ---: |
| Terrain inferences | 176,592 | 32 | 2,745 |
| Map demo asset | 243,819 | 2 | 5 |
| Map main | 96,198 | 15 | 1,198 |
| Terrain main | 17,545 | 1 | 309 |
| GIS mutation bridge | 7,198 | 1 | 88 |
| GIS hub composition | 31,457 | 5 | 505 |

Terrain inferences reaches the generic 32-file cap exactly; Map demo asset has 18,325 bytes of generic byte headroom. The scans are advisory: they do not prove Cargo graph reachability, feature flags, exact target flags, package-specific limits or stable live inputs. The bridge is a binary and was scanned using its declared `[[bin]]` entry. Complete results are in generated `gis-advisory-wasi.json` and `gis-advisory-native.json`; executable input is `gis-advisory-scan.ts`. No Cargo, graph or compiler process was started.
