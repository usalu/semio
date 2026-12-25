# Handover: disk and hub load, 24 December 2026, 08:27

All work halted on the user's order. No collector, watcher or probe of this session runs.

## Stages (`~/.local/share/semio/disk-stage/<name>`, edited files below `tree/`)

| Stage | State | Content |
|---|---|---|
| `births-census` | handed to the landing session, not live, bases unmoved, no confirmation seen | partition images no longer counted a second time as "retained-births"; `held-stale.evidence.jsonl` removed 7 days after its marker. Tests 2/0, 1/0, mesh 59/0, quick check passed. No Rust twin |
| `install-keep` | handed to the landing session, not live, bases unmoved | tests 44/0, quick check passed |
| `hub-store-reclaim` | handed to the landing session (bundle D), not live, bases unmoved | tests 7/0, 25/0, 199/1 (the same failure on the unchanged baseline, blocker g1-server-1368) |
| `git-pack-audit` | queued with landing; 1 file pending, 2 whose base moved | check whether it landed before re-staging |
| `overlays-owned` | landed (11 files equal the tree, 5 moved on since) | |
| `snapshot-base-home` | equals the worktree | the landing session meant to restore one argument when landing |
| `content-store`, `unit-cache`, `unit-cache-unsupported`, `overlays`, `nested-repo-seal(-shared)` | partly live, the other files have moved bases | compare file by file before any reuse; until the unit-cache work lands, workers answer "hash area not supported" |

## Hub reclaim: conditions

1. Fleet-worker-recovery reports the roots list as final.
2. The coordinator gives the user's yes. No blob is deleted before both; never while a landing runs.
3. `hub-store-reclaim` is live. Nothing is deleted while `/Users/Shared/semio-store/v1/reclaim.json` is absent (it is).
4. Then write it by hand: `{"version":1,"snapshots":true,"blobs":…,"rootLists":["~/.local/share/semio/save-roots-2026-12-23/roots.jsonl"]}` (absolute path), dry run first, first real run by hand, nightly afterwards with a report line.

Dry computation of 23 December: keep 13 snapshots (4.16 GB), delete 109 (34.59 GB). See `hub-reclaim-dry-run.md`.
Never remove anything below `~/.local/share/semio/{unpublished-edits,m13-,outage-}*`. The git pack stays untouched until the user decides.
Older holds that stay: no clean-up on m04, m05, m06; on m03 and m13 only unit-cache, content store down to its cap and cache images, dry run first, no mesh `collect`.

## Workers low on disk (GiB free at 08:27)

| Worker | Free | Note |
|---|---|---|
| m17 | 10.1 (8.1, 8.8, 12.2 earlier this morning) | rust partition 18.4 GB and products 3.1 GB held at every dry run; nothing was removed by the watcher |
| m01 | 12.5 | switched off for readiness by the operator: leave |
| m07 | 13.5 | |
| m16 | 16.1 | |
| m18 | 18.0 | status stale (264 s) |
| m10 | 18.9 | |

Hub: 74.0 GiB. The jump of 06:04 (to 131 GiB in 30 s) has no identified cause (`hub-space-jump-2026-12-24.md`).

## Second checkouts `~/.l/5312` (m17) and `~/.l/f252` (m18): owner unknown

Nothing was removed. On the hub, the replica store records of both machines name neither hash, and no path tried hashes to them (the folder name is the first 4 hex of SHA-256 of the checkout path). Known from earlier: m17 has mounts below `x/p/m` and `x/p-85664885/m`; m18 below `x/p/m` and `x/p-1d6af6d1/m`, image `x/p-1d6af6d1/fixed.dmg` 9.77 GB. Marker, last write, lanes and processes are **not** read yet.

## Dependencies images (`.cache/b/d`: 19.5 GB m14, 17.38 GB m18)

The share of old package versions is **not measured** on any machine. Hub only (directory, not an image):

- `m/j` 9.4 GiB: 6 generations of 1.4 to 1.7 GiB, all current and bound; the collector's read-only plan retires none.
- `m/remote-execution` 5.3 GiB, `m/bun-cache` 3.6 GiB, `m/python` 1.25 GiB.
- A generation collector exists (`⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection`), run by `repo cache gc` and the storage clear target `dependency-generations`. When it last ran is not established. The Bun package cache is emptied only as a whole, on disk recovery; no collector for single old versions was found.

## Next step

Run `probe-images-and-checkouts.test.ts` (in this folder, read-only, untested: it was stopped on the hub before printing) with `repo fleet run --on=g1-m14 test-file <path>`, then m18 and m17. It answers both open questions: package versions in and outside the present lock files, generations, and per `~/.l` folder the marker, last write, mounts and processes. Its `du` and `lsof` take minutes, so run it in the background. Then decide on the m17 wait: `python3 watch-held-partition.py g1-m17 rust 5 12` runs the collector as soon as the partition is free.
