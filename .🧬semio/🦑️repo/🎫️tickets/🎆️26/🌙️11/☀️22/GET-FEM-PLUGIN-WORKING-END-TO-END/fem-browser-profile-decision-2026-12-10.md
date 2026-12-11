# 🏁️ FEM Browser Build Profile Decision (2026-12-10)

All three builds are FEM wasm components. They were measured with the same matrix subset on this machine; every run also had background agent builds going.

| Profile | Settings | Core size | 2D boot | 3D boot | 2D select | 3D select | 2D undo | 3D undo | 2D edit X | 3D edit X |
|---|---|---|---|---|---|---|---|---|---|---|
| `prototype` | opt 1, debug-assertions | 245 MB | 45 s | 30 s | 3.5 s | 3.8 s | – | – | – | – |
| `browser` | opt 3, cgu 16, no LTO | 383 MB | 26 s | 91 s* | 2.1 s | 3.2 s | 2.2 s | 2.7 s | 2.8 s | 3.2 s |
| `browser-small` | opt s, thin LTO, share-generics | 166 MB | 28 s | 27 s | 2.1 s | 2.3 s | 2.6 s | 2.8 s | 1.7 s | 2.2 s |

\* Measured during a full matrix run while a build was running.

## Decision

`browser-small` is the browser profile. It is about as fast as `browser` for interactions and boots faster. It also downloads and compiles less: 166 MB against 383 MB, and gzip delivery shrinks the transfer further.

Profile files:

- `native-fem-fast-profile.toml`
- `fem-wasm-pipeline.sh`, run with `FEM_PROFILE=browser-small` (lane `C:\t\ws`)

## Next

Interaction latency (1.4–2.8 s per command) does not depend on the optimisation level. It comes from structural per-command guest cost: about 26–97 turns per command, with MB-scale retained copies. See `fem-command-cost-2026-12-09.md`.
