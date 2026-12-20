# Coordinator `~/.l/3f08` retention (g1-server, 2026-12-19)

## Findings
- `~/.l/3f08/s` (106 GB by `du`) = **source snapshot lanes** of the checkout (writer: `🏗️build/📸️snapshot`, base `<short root>/s`): `main` (incremental coordination lane, never pruned), `compile-health`, `repo-2`, `repo-5`, `repo-6`, each ~207k files / ~21 GB logical, plus `<lane>.manifest.json` (60 MB each), `.used`, `.lane-readers`.
- Lanes are **APFS clones** of the live tree: `du` counts every clone in full, but the physical cost is only the blocks that diverged from the live files. Retiring `repo-2` and `repo-5` (about 42 GB logical) freed under 1 GB of the Data volume (free went 84.4 to 85.0 GiB). The lanes are therefore not what holds the free space at the 74 GiB cache reserve.
- `c` (12 GB logical) = frozen native checkouts `c/<12 hex>` (also clones): `2994d908d89f` has a live `cargo build` cwd; `4edb94e2d1dd`, `8acc507c5748` are older (13:50, 12:43), left to the checkout-snapshot collector (retained 3, already bounded).
- `x` (7 GB physical) = mounted unit images `x/p/fixed.dmg` (45 MB physical) and `x/p-16c1dec9/fixed.dmg` (8.4 GB physical, mounted, live). Not touched.
- Physical large consumers (not clones): `.cache/b/r/fixed.dmg` compiler image 64 GB logical / ~42 GB physical (mounted, live); `~/.cache` 43 GB (cas 35 GB); `.cache/b/g/fixed.dmg` 1.2 GB physical; `.cache/b/d` 16 GB; `.cache/b/r/s/pe6920/fixed.dmg` shard image 16 GB logical / 46 MB physical (the only shard; `shards.jsonl` has the single `born` row, so no stale shard images exist).
- Existing retention: `storage.keepHours` 8 and `storage.maximumLanes` 6, pressure pruning only below the disk-recovery target. Gaps: (1) nothing bounded idle lanes below 8 h / 6 lanes, so up to 6 x 21 GB logical of diverging clones sit idle; (2) the pruner trusted only the lane lease, but a command that merely stands in a lane (cwd, e.g. a `compile-health` run) holds no lease.

## Incident
My first prune (forced pressure, quiet 15 min) retired `compile-health`, which had running `repo`/`cargo`/`bun` processes with cwd in it and no lease. I killed the detached delete after about 4 s, renamed the tree back and restored every missing non-`.cache` entry from `repo-6` (same digest `dd21dd04...`, generation 688): 0 differences remain. The sidecars `compile-health.{manifest,lane,receipt,linked}.json` were removed, so the next capture of that lane recaptures it. Running processes kept their cwd.

## Fix (schema-first)
- `📸️snapshot/🔣️.json` + schema: `storage.idleMinutes` 60 and `storage.recentLanes` 3.
- `📸️snapshot/🧹️lanes/🏃️held.ts` (new): `snapshotFolderHeldV1` (process cwd listing via `/proc` or `lsof -d cwd`); `snapshotPruneV1` (lane-store and leaf) now skips any lane a process stands in (option `held`).
- `snapshotPruneIdleV1`: steady-state retention (every idle lane beyond the 3 most recently used and quiet 60 min goes, whatever the free space). The capture path (`📸️snapshot/🟦️.ts`, after every command) now calls it instead of the age/count-only prune, so every capture enforces it.
- Tests: `🧪️tests/🔒️lane-in-use/idle-lanes.vectors.json` + `idle-lanes.test.ts` (JSON vectors, SQLite window-function oracle, standing-process case). Existing `lane-in-use` and `orphans` suites: 15 pass.

## State
- Before: Data volume free 84.4 GiB (coordinator reported ~79). After: ~83 to 85 GiB (concurrent builds consume what lanes release). The 130 GiB target is **not reachable from `~/.l`**: its content is clones. Remaining physical levers: `~/.cache/semio/cas` 35 GB (`repo cache gc`, another agent's `--reclaim` run was active), the 42 GB compiler image (live), Docker VM (user's).
- `repo fleet collect g1-server --what=overlays,...  --dry-run` was queued but exited 143 under load without an answer.
- Stale `bun` resident journal pid 87495 (1 day old, cwd live checkout, command path in the already retired lane `repo-3`) is a leaked process; left running.
