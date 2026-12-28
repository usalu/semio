# Release disk reclamation audit

Read-only inspection at 04:06–04:07 UTC on 28 December 2026. Available space was 20,689,936,384 bytes (19.27 GiB), above the previously reported hard floor of 14,495,514,624 bytes (13.5 GiB). Values are transient. The earlier official retired-cache dry run found no eligible entries. Nothing was deleted by this audit.

No path is currently established as a safe deletion candidate. Prioritize the supported custody-aware retired-cache dry run if the floor approaches. Only consider an individual directory after its owner confirms it is retired, its contents are regenerable from retained inputs, no release or other work depends on it, and current custody and process checks pass. Rerun these checks immediately before any authorized reclamation. Age, directory names, and a process snapshot do not prove retirement.

| Path | Allocated size observed | Evidence and limitation |
| --- | ---: | --- |
| `~/.g/rewrite-state` | 149,640 KiB (146.1 MiB) | Product state includes browser release modules and a `trinity-rewriting` session. It appears generated, but could belong to other ongoing work. Current GIS provenance identifies `~/.g/state`, not this state; that does not establish other owners have retired it. |
| `~/.g/win-store` | 339,952 KiB (332.0 MiB) | Contains a framework source tree and `before.json`; not established to be disposable cache. |
| `~/.g/win-src` | 908,876 KiB (887.6 MiB) | Contains framework source, manifests, an original lockfile and job context; not established to be disposable cache. |
| `~/.g/ui`, `~/.g/rewrite` | Not measured: bounded five-second `du` calls timed out. | Both are frozen source copies. `site/env.sh`, `ship.sh`, and other retained scripts still default to `ui`; old reports identify it as a GIS build workspace. The latest recorded GIS materialization used `next` and `state`, but this is not proof no active or future operation needs `ui`. |
| `~/.g/own` | 0 KiB reported | Source-copy directory; no meaningful space to recover. |

The bounded `du -sk` figures are filesystem-reported allocated blocks, not guaranteed reclaimed physical bytes: APFS clone sharing, hard links and snapshots can change the realized free-space increase. A visible-process `lsof -n -w` snapshot returned no paths containing `/.g/`; a `ps -axo pid=,command=` snapshot found no explicit command-line references to the inspected old paths. These observations are limited to what this account and the tools could see, do not establish absence of future use, and do not replace repository custody checks. A recursive `lsof +D`/unbounded size query was stopped after it failed to finish promptly.

Preserve the active `next`, `target-next`, `target-tests`, `state`, `named.wasm`, tool and Cargo homes, staged Pages release and source, and all user data. No reclamation is authorized by this report.

## Reclamation at the hard threshold

The host reached the 14,495,514,624-byte hard threshold while staging Stdio. Two generated Vite inputs for the verified n1 candidate had no visible open handles or changes since 03:14 UTC. Removing those superseded intermediates freed 177,934,336 bytes at measurement time. The assembled n1 candidate and actual Pages checkout remain available.

The marked private Cargo target at `~/.g/target-next` was subsequently checked for open paths. The most recent file in its `wasm32-wasip2/release/build` subtree was over 109 minutes old. Only that regenerable Cargo build dependency subtree was removed. The frozen source, retained staged site and 214,975,715-byte raw GIS component were present afterwards. Free space rose from 14,368,387,072 to 18,149,588,992 bytes. Active managed targets are elsewhere. The official general collection preview reported 82.3 MiB eligible but could not take the quiescent lease while another collector was active.

A separate older frozen checkout at `~/.g/ui` contained a generated dependency installation last written more than 40 hours earlier. The newer frozen checkout and the older rewrite checkout have independent dependency paths. The old installation had no visible open handles and its authored lockfile and sources were retained. Removing only its `node_modules` recovered 18,206,720 physical bytes, substantially below its allocated-file tally, which is consistent with shared filesystem blocks. The older fallback will need dependency hydration before it is reused.
