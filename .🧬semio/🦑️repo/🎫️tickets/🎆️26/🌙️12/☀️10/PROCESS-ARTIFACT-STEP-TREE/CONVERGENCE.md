# 🔀️ Offline Replica Convergence (g1-m13, 2026-12-11)

## Situation
- The replica daemon on this machine died on 2026-12-05 18:42 UTC. The fleet entry shim retries every minute, but the consented launcher `~/.local/share/semio/launcher/bin/repo` → `versions/5076492a40c1638d` (built Nov 29) exits 1 at once.
- So, since then, local edits never reached the fleet and fleet edits never reached this machine.
- Local `HEAD` = `3093924cda35` (archivist commit of Dec 4). Fleet = `origin/🐙ueli/⛳wip` `2dab52f85178` (3 archivist commits, Dec 6–9). The fleet changed 22,657 files in that range.

## Safety net
- All 5,944 locally changed or untracked tracked-path files are in `~/semio-offline-backup/local-work-2026-12-11.tar` (192 MB).
- The old HEAD is in `HEAD.txt`, the replica-death cutoff in `cutoff.txt`.
- Per-collision review bundles are in `~/semio-offline-backup/review/NNNN/`: `path.txt`, `base`, `remote`, `local`, `merge-diff3`. The mapping is in `converge-applied.json`.
- These are all outside the replicated tree.

## Method (`converge-offline-replica.py`, no git working-tree commands)
| Class | Count | Action |
|---|---|---|
| Fleet-only change | 17,464 | Fleet content written |
| Fleet-only deletion | 913 | Deleted, empty folders pruned |
| Identical on both sides | 2,912 | Nothing |
| Both changed, clean three-way merge | 286 | Merge written; both sides kept |
| Both changed, local file last written before the replica died | 989 | Fleet content written: local only held fleet state the fleet superseded |
| Both changed after the replica died, real conflict | 297 | Local kept; resolved by agents |
| Local edit, fleet deleted or moved | 11 | Local kept; ported by agents |
| Local deletion, fleet edit | 2 | Local kept; decided by agents |

The verification dry run afterwards shows 22,281 files identical to the fleet. The 279 merged files carry local work on top of the fleet. The remaining items are only the review set.

## Resolution of the review set
- `CONVERGENCE-REPO-REPORT.md` covers the repo tool, os, filesystem, tickets and `Cargo.lock`.
- `CONVERGENCE-PROCESS-REPORT.md` covers the framework process module and plugins.

## Still needed from a human
- The replica daemon stays down until a rebuilt launcher is installed at `~/.local/share/semio/launcher/bin/repo` and the macOS Documents-access dialog is accepted.
- Until then, the converged tree, which holds the fleet's state plus this machine's local work, is not replicated to the fleet.

## Correction: tool trees reset to the fleet (03:43–03:50)
- **What broke:** after the first pass, `repo` itself failed at startup. Fleet files and kept-local or half-merged files in `🧰️framework/🛍️products/🦑️repo/` and `🧰️framework/🔨️modules/🏃️process/` disagreed on exports. Examples: `machineStateResolveV1` and `nativeImageKickEffectiveV1` were missing, and `laneRecoveryClaimNameV1` was declared twice.
- **Reset:** every tracked file under those two roots was set to the fleet commit `2dab52f85178`; 1,064 + 132 files. Afterwards `repo` starts and the tree equals its sealed snapshot.
- **Saved first:** the live versions before the reset, including all merge attempts, are in `~/semio-offline-backup/live-before-fleet-first.tar` and `live-before-fleet-first-2.tar`. Untracked local-only files there were left in place.
- **Re-applying local work:** the post-Dec-5 local work under those roots is being re-applied on top of the fleet by one agent. It works in sequential batches and checks `repo` startup plus tests after each batch. See `CONVERGENCE-REPO-REPORT.md`.

## Outcome of re-applying local work (2026-12-11)
- **Repo tool and framework process roots** (263 review entries), from `CONVERGENCE-REPO-REPORT.md`:
  - 53 were ported on top of the fleet. That includes the python-oracle requirement in 50 test files, now via the fleet's `requireTestToolV1("python")`, orphan grant-file reaping and blind-notice reset.
  - 3 were already in the fleet, and 2 were not applicable.
  - **205 were not ported:** the fleet rewrote the same subsystems (backfill horizon, charge floor, door observer, machine-state resolver, retained-origin inspection).
  - **Local-only modules not wired in:** disk-reservations, memory-peaks, native image generation, relayout move, lane placement, `--detach` runs and graph-identity remain in the tree but are not wired into the fleet files.
  - All unported local versions stay in `~/semio-offline-backup` (`local-work-*.tar`, `review/NNNN/local`, `live-before-fleet-first*.tar`). The report gives the reason for every id, so whoever owns the repo tool can recover them.
- **Plugins and `Cargo.lock`** (`CONVERGENCE-PROCESS-REPORT.md`):
  - All resolved. The process3d tests from the fleet now use the tree model's `input`.
  - `Cargo.lock` is the fleet version.
- **Startup gate:** `SEMIO_REPO_SEAL=promote repo capacity status` exits 0 on the final tree. Plain `repo capacity status` runs the last sealed snapshot and can hide a broken live file.

## Launcher Reinstalled, Replica Back (2026-12-11 07:10)

- **Cause of the dead replica and of every `repo cargo` refusal:**
  - `~/.local/bin/repo` was still launcher 1.0.0 from Dec 5, and the fleet code hands every build step and generator to it.
    - It does not know `--semio-repo-registry-handoff`, which produces "this is the launcher only".
    - With it, `repo cargo` failed with `cargo-native-only`.
  - This shell did not have `SEMIO_MACHINE_STATE_DIRECTORY` set, so the bootstrap looked for its cache images under `<checkout>/.cache/b/*` (the old layout) instead of `~/Library/Caches/semio/state/3f08bbea/b/*`, where they are mounted.
- **Fix, with no human step needed:**
  1. `SEMIO_MACHINE_STATE_DIRECTORY=$HOME/Library/Caches/semio/state/3f08bbea bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh` rebuilt the launcher (1.1.0) at `~/.local/share/semio/launcher/bin/repo`.
  2. The same variable plus `repo run repo-mcp:install`, run from a plain-cargo build of `semio-framework-repo-cli`, installed the full native command at `~/.local/bin/repo`. The old binary is kept at `~/semio-offline-backup/local-bin-repo-2026-12-05`.
- **Old-layout leftovers moved aside:** stale image records in `<checkout>/.cache/b/{l,o,t,n}` from boot session `AF387C00…`, now in `~/semio-offline-backup/stale-cache-b*`.
- **Replica:**
  - `repo replica status` reports the daemon running (pid 85865) and synchronization on, with 0 incoming.
  - It also reports "store has not answered (stalled)", even though `/Volumes/semio-store` (NFS) lists fine. The daemon says it resumes by itself.
  - Once it syncs, the converged tree goes to the fleet. The replica keeps every overwritten file in `.cache/f/lost`.
