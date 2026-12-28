# Host ports dependency audit

Read-only check after Process Release run `20261228T082128638Z-72804-7he3ar` failed to load `🧑‍💻dev/🪝️host-ports/📄️document-access/🟦️.ts` from snapshot `e9fcfeb642d1ce4fc5e7df3724ab7f0434b192d016e3da693c32e5825065d58f`. Recovery of that source belongs to the assigned peer.

Live direct relative imports and all literal relative runtime imports reachable through the existing host-ports subtree were checked in run `20261228T083254275Z-13561-i32rtn`: eight TS/TSX modules visited, only missing target was document-access. The catalog, shell artifact access and wasm bindings direct paths exist. This bounded scan does not resolve package aliases, verify named exports, or prove the whole production graph.

The current live importer and the file currently at the captured source mount `/Users/ueli/.l/3f08/s/repo` have identical SHA-256 `f5b9e45eb9a6e74029489659a5a5f75d6a0e15a4d8d45b65e483e973017c501f`; their wasm-bindings files both hash to `f9b5b1274652ee65734a80b3b4ecc9883e4ac23fa24adc9d66a5c3be199f35b4` (run `20261228T083314911Z-14713-bs00jr`). No build, edits to product sources, or broad graph scan was performed.
