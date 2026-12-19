# Worker setup failures grouped by root cause (2026-12-18 15:25 to 15:50 CET)

Sources: `repo fleet why-not-ready`, `/Users/Shared/semio-store/v1/origins/<origin>/{ready.json,ready-log-*.txt,memory.json,sidecars.json}`, mesh `status`.

## 1. APFS commitment refusal (m10, m11, m18, later m20): fixed in source

- Error: `APFS host commitment would exceed free space above its reserve` with `reason: held-commitments`. m10: available 42.4 GB, floor 24.5 GB, held 17.2 GB (4 images x 4 GiB), requested 4.3 GB.
- Cause: `projectHostCommitmentJournalV1` kept the growth reserve of every standing image charged until its retirement (`reserved` then `bound` then `released`; only `released` subtracted). A bound image already holds its blocks, which are in the measured free space, so every image counted its reserve a second time for its whole life. The charge grew by 4 GiB per partition (d, g, l, n, o, p, r, t, ...), so after a few partitions a 233 GB Mac with 40 GB free could never birth another one. The docstring already said "unfinished reservations retain their charge".
- Fix: only unbound (reserved, not yet bound) rows charge; bound rows stay in the journal for exact retirement identity but charge nothing. File: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts`.
- Tests: `🧪️tests/🔣️.json` new case "a bound image keeps its row but no longer charges the host"; the SQLite oracle in `🧪️tests/🟦️.ts` now sums unbound reservations only (`bun test` host-ledger tests: 3 pass).
- Result: m10, m11 left the APFS error (m10 `ready.json` has no `lastFailure` after delivery), m10, m11, m18 and m20 register and take work.

## 2. Memory-guard refusal on idle 16 GB workers (m13, m16, m08): fixed in source, m08 and m13 partly environmental

- Error text: "Free memory below the floor plus the measured peak of the stage" (m13: 4597 available, 6553 floor; m16: 5479 available, 7044 floor).
- Cause: one kernel pressure `warn` reading was charged three times: (a) the floor was raised by `memoryFloorPressure` (warn +10 %, swap-out +5 %, compressor +3 %), (b) the learned peak of the stage (clamped only against the unraised floor, up to 3891 MB) was added on top, so floor plus need reached 40 to 48 % of a 16 GB machine, (c) the warden hold was asked with the raised floor as the need, so `fits` (available minus need at least guard) failed by ~140 MB at 5.4 GB available although the warden itself already handles pressure.
- Fix in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`: `readyStageNeedClampV1` takes the actual (raised) floor, new pure `readyMemoryGateV1` (floor plus need never above `stageNeedShareBasisPoints` = 30 % of the machine unless the raised floor alone is larger), the warden hold is asked with the unraised floor.
- Tests: new language-agnostic `🧪️tests/🧮️stage-need/pressure-gate.json` and `pressure-gate.test.ts`, checked against an independent Python reading of the policy (7 cases: idle 16 GB under warn passes at 5479 MB, 4597 MB waits, critical needs the raised floor, 32 GB host, unknown availability). Existing stage-need and early-admission tests pass (73 of 74 in the ready suite).
- Result: m13 now reports `4135 MB available, 4915 MB floor` (30 % of 16 GB, down from 6553); m16 is no longer memory-held (its current blocker is the compile break below). m13 is still short by 0.8 GB: it only has 4.1 to 4.6 GB available while idle (macOS file cache and compressed memory, no worker load), the policy asks one native stage peak (about 4.7 GB). Lowering `stageNeedShareBasisPoints` would be a tuning decision without measured evidence, left unchanged.
- m08: not a threshold bug. `memory.json`: 16 GB host, 11.8 GB swap used, 8 GB compressed, and a foreign `VTDecoderXPCService` holding 33.7 GB (a leaking user process). The warden correctly holds. Operator: quit or kill `VTDecoderXPCService` (or reboot) on m08.

## 3. Install compile errors (m03, m14, m15, m20, also m07, m16, m18): transient breaks of the live tree, no source fix needed

Every error seen was an in-flight edit of another agent that the native fallback froze into its snapshot: `semio-framework-repo-cli` (`fleet_archive::install_download` signature and `ArchiveRuntime` fields, E0308/E0063), `semio-build-scheduler` (`crate::session` path under `termination/admitted/unix`), `semio-framework-repo-prelaunch` (E0599 `Option::code`), `journal::Record.phase` private (E0616), and a missing workspace member `semio-os-flow-host-authoring-plans`. I checked the first two in the current tree: both are already corrected (`super::super::session`, matching `install_download` arguments). The workers retry by themselves (readiness back-off plus `readySourceRetryV1` on changed trees). The earlier diagnostic fix (cargo tail in the refusal) made each of these visible in one `why-not-ready` call. Structural cause: the fallback builds whatever the replica copied at that second, in a worktree with dozens of concurrent writers; it only converges in a quiet window. Suggested long-term fix (not done, design change): build the install from the last sealed snapshot that compiled on the server instead of the live tree.

## 4. Sidecars missing on m06 and m08

- m06: the roles `build-agent` and `compile-health` crashed 96 and 97 times in a row with `Export named 'machineResolvedPathV1' not found in machine-state/🟦️.ts` (transient replicated half edit; the function is local in the current tree) and sat in the 300 s crash ladder, `ready.json` was a stale `loop-failed` from Dec 17. After the adopt and replica restart m06 registers as a scheduler worker (10 cores, running 2).
- m08: no sidecar because the launcher refuses (`memory-low`, see section 2, now also `supervisor-code-stale`).

## 5. Not part of this work (other agents or operator)

m04 (`disk-unfit` / `disk-guard`) and m12 (`rust` cache image needs 24640 MiB, 12.4 GiB free) are disk cleanup; m05 probation; m09 never enrolled; m19 retired; m02 and m21 offline. m17 `typescript@absent -> installed` capture error persists (dependency installer capture race, not analysed). The ready suite has one failing test unrelated to this work ("retry exit 75 waits the first back-off", received 120000 instead of 30000).

## Delivery

- Promotion: `SEMIO_REPO_SEAL=promote repo doctor --only=tools` ok, sealed snapshot `0102f28a379b`.
- Bootstrap code snapshot (sealed with the ticket script `seal-and-publish-mesh.ts` after one `code-changed-while-copying` retry): `1ec9f019ee495dc21065b0166c6c8edc91fba0cf88b453fd7a4978970b954f90`, contains both changes.
- `repo fleet mesh call <origin> adopt <digest>` on m01 m03 m05 m06 m07 m08 m10 m11 m12 m13 m14 m15 m16 m17 m18 m20 m21 (17 workers, m04 skipped because its disk is full): all `ok`, 4075 files each; the adopt restarted the replica itself (restart before and after pids returned), so no separate `restart-replica` was needed.
- Verification at 15:50: `repo fleet status --section=hosts`: 13 of 22 free, 5 busy, 3 offline, 1 unknown, 144.8 of 190 cores free; scheduler workers with headroom: m01, m03, m06, m07, m10, m11, m12, m14, m16, m17, m18, m20 (m06 newly registered); still refusing without headroom: m04 (disk), m13 (memory 4.1 GB), g1-server; m08 absent. `repo remote-execution status`: scheduler up since 14:46:44Z, 138 completed, 4 executing, 0 failed.
