# 💽️ Disk collectors, 2026-12-23

Free space (`df -k /Volumes/SemioBuild`, the shared APFS container): 4.55 GiB before, 17.7 GiB at the end of the pass (a Cargo check of another worker was writing meanwhile; the peak was 20.2 GiB). Gains below are `df` differences around each step.

## Collected

| Step | Owner | Gain |
| --- | --- | --- |
| 11 idle release lanes p0b1e40 p19041d p46625d pd46414 pd9c534 pfc62de q63076f qbcad80 qfbd00a qa9f8e0 qe9dd48 | unit-cache exact-lane operator | 13.73 GiB |
| Bun package cache of the release store | `cache gc --area=dependencies` (disk-recovery bun flag) | 0.06 GiB (1.8 GB apparent, clones of the generations) |
| 1871 worker blobs | `cache gc --area=remote-execution-worker --reclaim=2GiB` | 0.77 GiB |
| Policy pass (graph publications, 560 CAS objects) | `cache gc` | below the noise of the running build |

Kept: lanes p84cfd9 and q4e94b2 (07:29 remodel component build), q8ece27, q143b8d, qb319bc, and all units (844 kept by policy).

Side effect of the policy pass: its tool check found `trunk 0.21.14` missing and built it into `/Volumes/SemioBuild/state/b/r/m/cargo/home/bin`.

## Fixed

`cache gc --area=dependencies` joined the dependency store to the checkout and ignored `SEMIO_MACHINE_STATE_DIRECTORY`, so the release store was never collected. It now resolves through `🧹️cache-gc/📦️dependency-store/🟦️.ts` (test beside it, 1 passed).

## Not collectable by policy

- `d/m/j` (9 GiB in each of `.cache/b` and the release state): not six old generations but the current one of each of the six dependency scopes. Nothing to retire.
- `~/.l` (25 GiB apparent): source snapshot lanes, mostly clones; collected only by disk recovery under pressure. Lanes were in use.
- `state/b/g/m` (4 GiB), `r/m/components` (1.8 GiB), `cache/implementation` (4 GiB): within the retention or budget of their owners.

## Needs a decision

- `/Volumes/SemioBuild/cut-state`: 22 GiB apparent, untouched.
- `🗑️generated/b` of this ticket: 9.7 GiB, in use.
- `~/.rb`: 19 GiB, pg is served from it.

## Next time

```sh
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
S="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts"
U=/Volumes/SemioBuild/state/b/r/m/u
for l in "$U"/l/*/; do cat "$l/lane.json"; echo; done                 # crate and usedMs of every lane
bun "$S" --semio-unit-cache plan --root "$U" --lane <id>              # eligible | held | unavailable
bun "$S" --semio-unit-cache gc   --root "$U" --lane <id>
SEMIO_DISK_RECOVERY_BUN_CACHE=1 repo cache gc --area=dependencies
repo cache gc --area=remote-execution-worker --reclaim=2GiB --dry-run  # then without --dry-run
repo cache gc --dry-run                                                # then without --dry-run
```
