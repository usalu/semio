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

## Second pass, 19:44–19:47

Free space by `df` on the shared container: 11.3 GiB at 19:44:48 (it had already risen from below 6 GB by itself), about 15 GiB afterwards. Other processes were writing meanwhile.

| Step | Owner | `df` around the step |
| --- | --- | --- |
| lane p6e09d1 (remodel build 15:40–16:30, superseded) | exact-lane operator | 11.17 → 14.13 GiB |
| 2104 worker blobs, one dead worker | `remote-execution-worker` | 14.01 → 16.01 GiB (14.99 GiB 15 s later) |
| up to 2439 further worker blobs (0.58 GiB in the preview) | `remote-execution-worker` | 14.94 → 15.49 GiB |

- The old raw unit store (`~/.cache/semio/cas`) gave nothing: the host's own guard emptied it at 19:27 (521 MB); 6 MB of records remain. No process had a file in it open at 19:47.
- Kept: pa82a1d and q3bf74c (component build that ended 19:04), pdb484d (`space`, held) and pdca444 (`space` from 17:18), qb319bc and q143b8d (`semio-hub`), q8ece27 (0.2 GB), `cas-components`.
- Next candidate: pdca444, 2.3 GB, `eligible`. It belongs to the failed `space` build of 17:18; the current run has its own lane pdb484d.
- Update: the Hub session released pdca444; the exact-lane operator removed it.
