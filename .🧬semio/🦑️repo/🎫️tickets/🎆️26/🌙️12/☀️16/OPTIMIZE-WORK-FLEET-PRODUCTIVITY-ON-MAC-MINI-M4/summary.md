# 🚜 Fleet Optimization Summary

Coordinator: g1-server (Mac Studio 32 GB). Fleet: g1-m01…m20 (Mac mini M4 16 GB / 256 GB), one Windows worker (g1-m05).

## Starting state (2026-12-16 22:53)

- 0 of 20 workers ready; 12 retired, 6 offline, several failing stages.
- Faults: repo install exit 75/143, `relinkDependencyOwnerLinksV1 is not a function` (m04), Windows "Directory partition capacity exceeded" (m05), overlay EACCES (m20), Bun layout (m03), broken crate `semio-framework-capacity-decision-charge`.
- Disk low on m13 (7.7 GiB), m16 (3.7 GiB), m08, m15; swap storms on m07/m08/m18; warden at 22 % of a core.
- Coordinator mesh calls all fail (no ED25519 host keys); `unit-cache` collection fails on every worker.

## Root causes and fixes

| Area | Root cause | Fix | Notes |
|---|---|---|---|
| Install exit 75 (fleet-wide) | Install requires the live build tool to load; any peer's half-written export (`casVolumeImageV1`, `repositoryPartitionReclaimRuleV1`, `requireRepositoryPartitionFitsHostV1`) blocks every install; promotion loop (70 s round inside 90 s bound) | Retry transient install ends with backoff (Rust reinstall flight); promotion chase bound counts last round; fallback to last proven bytes / sealed orchestrator | [repo-install-failures.md](repo-install-failures.md), [promotion-performance.md](promotion-performance.md) |
| Promotion speed | Whole-closure checks, per-entry re-hash of 11 × 4000-file snapshots | Incremental export/schema checks, cheap optional-import scan, shared drift session (14–18 s → 1.3–3.1 s) | [promotion-performance.md](promotion-performance.md) |
| Broken crate | Abandoned extraction compiled `💳️charge` and `🎫️queue` as standalone crates with `super::` imports | Removed both package manifests, workspace members and build-owner entries; `semio-framework-capacity-decision` checks clean | this ticket |
| Retirement | Operator-written `stale-base-write` retirements without `autoLift`; probation breach retirements never auto-lift | Rebaseline + lift m01, m02, m08, m13, m17; breach retirements now `autoLift` with a strike rule | [retirement-recovery.md](retirement-recovery.md) |
| 16 GB tuning | Warden duty 25 %, 8 local jobs, 12 GiB graph / 8 GiB cargo minimums, disk floor 15 GiB | Warden duty 8 %/3 %, 4 local jobs, 6 GiB minimums, 24 GiB hard floor, GC at ~41 GiB free, image budget 35 % | [capacity-tuning.md](capacity-tuning.md) |
| Offline workers | No sleep prevention, login-bound LaunchAgents, no TM/Spotlight exclusions, launchd maxfiles 256 | `ensure_power` (pmset), hygiene at boot, maxfiles LaunchDaemon, `["Aqua","Background"]` sessions, provisioning sets autorestart | [macos-host-audit.md](macos-host-audit.md), [macos-provisioning-hardening.md](macos-provisioning-hardening.md) |
| m20 overlay | `.fseventsd` is root-owned on a mounted volume | Marker write failure is non-fatal; volume stays in use | [overlay-and-partition-faults.md](overlay-and-partition-faults.md) |
| m05 Windows | Zero-byte recheck refuses a full partition after a finished compile | Capacity-only refusal at final recheck warns instead of failing | [overlay-and-partition-faults.md](overlay-and-partition-faults.md) |
| m04 relink | Mixed-generation code copy on the worker, not a source defect | Restart on current tree | [relink-fault.md](relink-fault.md) |
| Promotion starvation | A peer's half-written file blocks the whole candidate; install refused when the live tool did not load | Per-file fallback to last proven bytes (fixed point); install and current commands start the newest intact stored generation; refresh runs as `batch`, 1536 MB | [promotion-performance.md](promotion-performance.md) |
| Mesh | Stale `fleet-mesh` sidecar wrote empty `known_hosts`; entry hash ignored imported modules; own entry unsigned | Sidecar hash covers transitive imports; provisioned and signed here; 11 of 16 peers reachable | [mesh-host-keys.md](mesh-host-keys.md) |
| Re-retirement after lift | Rebaseline never looked at local-only files, which were then published as base-None puts | Caught-up rebaseline restores every non-head file; sweep moves unknown local files to `.cache/f/lost`; marker lift waits for the sweep | [retirement-recovery.md](retirement-recovery.md); takes effect after binary rollout |
| unit-cache collect | Child stderr discarded, cause unreadable | Error now carries the child's last output lines | [mesh-host-keys.md](mesh-host-keys.md) |
| m03 Bun layout | Skew while `auto = "disable"` rolled out to schema and bunfig | None needed; stage backoff recovers once the replica is consistent | [bun-layout-fault.md](bun-layout-fault.md) |
| Live tool load (fleet-wide) | Budget split dropped `requireRepositoryPartitionFitsHostV1` from `📦️budget/🟦️.ts` while `🏪️store` still imports it (stale ~55 min) | Restored in the root module on top of `📐️elastic` helpers | `persistent-opening.test.ts` still expects a fit call for `state`; the refactored store only checks `graph` (owner's follow-up) |
| Fleet-wide readiness stall (80 min) | Disk-image-ban migration removed `attaches` from the remote-execution schema but `build/🔣️policy.json` kept `refusalScopes.attaches`; build-agent sidecar crash-looped on every worker, readiness frozen at 23:23 | Removed the stale scope; workers publish readiness again within seconds | Diagnosed from `/Users/Shared/semio-store/v1/origins/*/sidecar-crashes.json` |
| Stale `attaches` again | `hostCapacity.attaches` reappeared in `build/🔣️policy.json` at 01:47 against the closed host-capacity schema and the disk-image-ban law | Removed; the new policy-files test now catches this | |
| Legacy image partitions | Disk-image removal expects `fixed.dir`; every machine still has `fixed.dmg` partitions → ENOENT | Partition opener treats unrecognised state as unborn (retain aside, rebirth) or refuses a still-mounted `m` with an eject hint; g1-server `l` reset by hand | [partition-self-heal.md](partition-self-heal.md) |
| Case-insensitive APFS | Directory partitions refused on default macOS volumes ("Case-sensitive host filesystem required"), so no Mac could birth one | POSIX hosts degrade to recorded fold-safe mode like Windows (fold guard prevents aliasing names); directory tests 19/19 | `📁️directory/🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts` |
| m17 registry handoff | Stale-launcher probe hit the frontend, never the published launcher, so a launcher pinned to an old runtime registry was reused forever | Launcher verifies before routing and answers `--semio-seed-verify`; bootstrap probes the published launcher and rebuilds it when stale | [registry-handoff.md](registry-handoff.md) |
| g1-server partitions | Converted all unheld image partitions to directory births; `t` must stay an image until the launcher can fall back to the user-cache bun (moving it killed the replica daemon once, restored within minutes) | Launcher runtime fallback and retain-aside of mounted legacy partitions | [partition-self-heal.md](partition-self-heal.md) |
| Disk on workers | Local build outputs (`dist`, `cargo-artifacts-*`, `.lake`, big logs) counted as census-only worktree source (m15: 64.5 GiB) | New `build-outputs` collect class | [build-output-collection.md](build-output-collection.md) |
