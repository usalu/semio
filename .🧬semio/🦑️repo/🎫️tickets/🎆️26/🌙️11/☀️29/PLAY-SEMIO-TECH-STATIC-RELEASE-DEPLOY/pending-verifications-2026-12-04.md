# Pending Verifications (2026-12-04)

Checks that could not run on the memory-starved host while the Play release ran. Run each once the release finishes.

| Change | Command | Status |
|---|---|---|
| Snapshot inventory fix (`📸️snapshot/📌️read/🟦️.ts`) | `repo typecheck -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts"` | tests pass (6, 14); typecheck killed by memory |
| Spotlight exclusion (`🏠️machine-state`, `📸️snapshot`, `🎭️stage-run`) | `repo typecheck` on the changed files | tests pass (14, 35); typecheck failed only on unrelated test typing, since fixed |
| Frozen execution (`📸️snapshot/🎯️source`, door `--source`) | the Play release itself | source test typechecks; fixture 7/7 |
| Energy snapshot-state crate | `repo cargo --store=shared --configuration=release -- build -p semio-s-artifact-energy-model-snapshot-state --target wasm32-wasip2` and snapshot-tests | `repo limits` clean; compile killed by warden |
| WFC fill crates, procedural schema descriptor | covered by the Play release; then crate tests | `repo limits` clean |
| Architect schema TS split | `repo typecheck` on the architect `🧬️schema` folder | not run |
| Lock-untracked limits checker fix | `repo test-file` on the limits lock fixture | not run |
| Snapshot digest test (`📸️snapshot/🧮️digest/🧪️tests/🟦️.ts`) | expects a 2-argument `snapshotDigestV1` (executable classification); implementation takes 1 | owned by another in-flight change |
| Snapshot lane reconcile (`📸️snapshot/⏩️advance/🟦️.ts`) | `repo typecheck` on the changed files | tests pass (42, 37, 18); typecheck queued |
| Edit-health lane observes descendants (`host-capacity/📡️sampling`, `edit-health/🔌️adapters`) | `repo test-file` on `host-capacity/🧪️tests/👁️descendants` and the edit-health tests; `repo typecheck` | not run (paused for release) |
| Graph slice resume and post-owner peak (`🕸️graph/📥️load`, `🪪️owner-vouch`, seal, discovery; stage `/private/tmp/claude-501/stg1`) | stage projection test, both typechecks, `repo land` | earlier tests and seal-digest pass; land pending |
| Snapshot lockfile batch refresh, `.nx` lane link (`🦀️cargo/📥️dependencies/🟦️.ts`, `snapshot-locks` and `nx-installation` tests) | `repo typecheck` once generated outputs are fresh | tests pass (1, 2); typecheck not run |
| Lane dependency binding (`📸️snapshot/📌️read`) | `repo typecheck` | tests pass; typecheck passed earlier |
| `workspace:deps-wasm` cache correctness | A cached "Successfully ran target deps-wasm" (12-04) left no `wasm-bindgen` in `.cache/b/r/m/cargo/home/bin`, and the release failed in `flow-wasm`. The task's installed tool is not a declared or restored output, so a cache hit is unsound. Declare the tool as an output, or make the task uncacheable / verify its tool on hit | follow-up |
| Disk housekeeping 2026-12-05 18:52 | Removed this ticket's obsolete frozen workspaces `~/.l/3f08/sp` (Dec 3), `sn` (Dec 4) and the empty `sr`, replaced by `--source=snapshot`; this freed 3.3 GB. Eleven `~/.l/3f08/st-agent-*` stage overlays from 12-04 and 12-05 are left to the tool's land-overlay collector | done |
| 16 GB worker budget (admission `unitCeiling` 16g: osReserve, graphPlan, enforcementExit, 161 carving/family/finalLinks entries; limits worker-class rows; land gate refusal) | `repo test-file` on the unit-ceiling test, `🚧️limits/🧪️tests/🟦️.ts` and `🚉️land/🧪️tests/🟦️.ts`; then land | worker-class 6/6, limits 13/13 (before the data), typecheck clean; ceiling, limits and land-gate tests not run (no capacity) |
| Build roots in `~/.l/<id>/c` and the path guard | the snapshot-roots test ("build root is no key input"), checkout-snapshot tests | short-base 7, path guard 11 and limits 17 pass; 4 checkout-snapshot tests failing from a concurrent edit |
| Job output `outputRoot` (node-gate) | rerun after release | node-gate 5, release-jobs 1 pass |
| Disk housekeeping 2026-12-05 21:05 | Removed 10 unheld `~/.l/3f08/st-agent-*` stage overlays (last used 12-04 15:05 to 12-05 03:32), freeing about 9 GB; kept `warm-0`. Follow-up: the land-overlay collector should retire idle `st-agent-*` overlays itself (it left them for 17 to 30 h while the disk fell below 8 GB) | done / follow-up |
| Post-link wasm tool admission (`post-link` broker target, `postLinkMegabytes` 2048, PATH shims) | wasm build via wasm-pack end to end; Rust scheduler build; typecheck | post-link tests 6/6; unit-ceiling 2 failing carving rows (`semio_s_artifact_stdio_semio_brep_member\|host`, unlisted `semio-os-flow-host-core`) to fix in the carving data |
| Puzzle per-dimension browser modules (ticket 26/12/05/PUZZLE-BROWSER-MODULES-PER-DIMENSION) | build stage `p` from generator, stage lock, tests, timed 2D cargo and wasm-bindgen, land | generator dry run OK; nothing compiled |
| Installed `repo` launcher staleness | `~/.local/bin/repo` (Go, 11-15) broke all live `repo test-file` when the dependency store switched to neutral-consumer bindings (12-05 22:55). Rebuilt from current source and installed atomically (old binary in the scratchpad). Follow-up: the launcher must self-check its build digest against its source and reprovision through `repo tools setup` (also `published/…/prototype/repo` and `~/.local/share/semio/launcher/bin/repo`) | fixed now / follow-up |

- 2026-12-06 01:13: frozen-execution launcher binding and PID-reuse-safe descendant cancellation (launcher-source-binding-2026-12-06.md), do after release.

- 2026-12-06 02:00: snapshot runs rebase shared-generation workspace links onto their own sources for the confinement check, but bun links in those generations still resolve at runtime into the checkout that built them. Target: per-consumer workspace link layer in bindings (provider-link-confinement-2026-12-06.md). Full storage reading test file not green due to concurrent edits; rerun.

- 2026-12-06 02:45: per-consumer generation receipts and lane-link keep (lane-binding-loop-2026-12-06.md); verify the release no longer restarts on binding-changed; run whole generation suite + typecheck after release.

- 2026-12-06 03:05: generation key includes workspace link root (generation-link-root-key-2026-12-06.md). Follow-ups: call javascriptDependencyWorkspaceLinksConfinedV1 in the producer at install time; simplify per-consumer receipts if redundant; rerun 👓️reading tests once the concurrent private-postorder break is fixed.

- 2026-12-06 03:15: readdir end-of-listing errno consensus + path in failure (workspace-edges-eperm-2026-12-06.md); not reproduced, verify the release passes dependency sync.

- 2026-12-06 07:50: release SIGKILLed (137) at 77 min with swap 6.6/7.2 GB. Found three concurrent `repo service host run` graph services (live 14 h, live 3 h, lane 3 h), each 0.5–1.2 GB mostly swapped; stopped the two live ones. Follow-up: one graph service per source digest, retired when idle; the warden should retire idle services before killing a build.

- 2026-12-06 08:20: `repo test-file` refuses Vitest config of 🧰️framework/📦️packages/🟦️typescript: "Uncaptured implementation import refused: …/j/2c23afc9…/node_modules/vite/dist/node/index.js" — check after release (possibly link-root key generations vs closure capture).

- 2026-12-06 08:50: graph service (lane source-bf30dda1) hung idle 28 min at phase source.served after boot-recovery/lease-sweep and access-proof (08:21:52); client waited without a deadline. Killed the host tree; client restarted it. Follow-up: service phases need a progress deadline; client must restart a silent service instead of waiting indefinitely.

- 2026-12-06 09:20: host reload identity key fix + start phase-stall deadline (graph-service-source-served-hang-2026-12-06.md). Follow-ups: ServiceStatus schema lacks sliceWorkers (2 reload tests fail); verify the release follows a re-promoted service.

- 2026-12-06 09:45: launcher seed reports declared version; installer verifies gate (launcher-version-gate-2026-12-06.md). `repo test-file` blocked by dom-components Vitest config uncaptured vite import (pending).

- 2026-12-06 09:30: dependency image (36 GB) ran full (ENOSPC in bun extraction). 29 generations, 12 referenced. Deleted 11 unreferenced (Dec 4 lane, Dec 5 22:54 shared-key) by hand: 13 GB free. Follow-up: the store must retire generations no consumer, receipt or pointer references before installing new ones, and size its install by the image headroom.

- 2026-12-06 10:18: release door hung silently for 29 min at "Capturing a consistent source snapshot" (no heartbeat, idle event loop, own lock + 2 snapshot-lease sqlite open). Killed and restarted. Also 590 snapshot-lease sqlite files under ~/.l/.snapshot-leases (leak). Follow-ups: capture progress deadline + heartbeat; lease file retirement.
