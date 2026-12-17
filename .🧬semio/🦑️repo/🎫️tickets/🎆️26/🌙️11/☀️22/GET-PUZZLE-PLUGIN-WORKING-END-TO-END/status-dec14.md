# Puzzle plugin: status on 2026-12-14

## Landed and proven
| What | Result | Evidence |
| --- | --- | --- |
| land-all-dec13 steps 5, 6, 3b, 7 | saved (bases checked) | `🗑️generated/land14-chain*.log`, `land-all-backup/` |
| 2D wire-format-guard test (doc comment order, kernel aliases, import) | compiles | `land14-6-tests.log` |
| 2D retained-mutation on live sources | 11/11, whole package green, `check --lib` clean | `a2f14-run2.log`, `a2f14-check.log`, `a2f14-2d-live.md` |
| Story fixes (meshes, no "?" avatar, Dream names, typed `gpu.unavailable` en/de) | vitest 19, bun 9, Rust 15 | `ast14-story-fixes.md` |
| Build admission: bindgen factor 38, 16g class reserve 7372 / post-link cap 6900, generate 2400 MB, hashed wasm symbol names, carving entries, typed unknown-worker-class | tests green | `abm14-build-memory.md` |
| Leftover debug prints removed (outside owned areas) | checks green for 3 crates | `adc14-debug-cleanup.md` |

## In work
| What | Owner file |
| --- | --- |
| 3D editor mount: original emission refused `UnsupportedOwner` (no registered native publication owner) | `am3d14-3d-mount.md` |
| 5D funded engine 41/41 and landing | `a5d14-5d-engine.md` |
| 3D import worst turn < 8 ms (probe broke compile) | `a3i14-3d-import.md` |
| Graph custody store refuses publication (`Invalid`): blocks `repo run` | `agc14-graph-custody.md` |
| Broken test targets: dev flow catalogue/port-types, graph-layout-run | `adc14-debug-cleanup.md` |

## Blocked on the user
- Fleet store `/mnt/semio-store` unmounted since the SteamOS update of 2026-12-09 (fstab and sysctl reset): root step `afl14-remount.sh`, details `afl14-fleet-resync.md`. Local backup `/home/deck/afl14-local-backup-2026-12-14.tar`.

## Next
Component (`semio-hub-puzzle-component`) → official `@semio-tech/puzzle-plugin:wasm` → activate 3D/5D/2D → serve 6012–6014 → time-travel en/de (runbook `aact14-activation-runbook.md`).
