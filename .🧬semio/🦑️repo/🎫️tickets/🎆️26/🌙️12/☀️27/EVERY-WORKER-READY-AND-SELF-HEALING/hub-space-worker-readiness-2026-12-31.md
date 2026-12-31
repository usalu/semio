# 🧮️ Hub space, worker readiness areas (31 December, read only)

**Answer (corrected 19:00).** 34.9 GiB as `du` counts it, in 28 folders, is group a (dependency and build caches in trial and temporary folders). **`semio/.cache/b/d` (13.9 GiB) is NOT in it and must never be deleted:** `node_modules` of the checkout is a link into it, so every build and service of the hub loads from there. "No program holds it" is no proof: packages are read and closed again. The large remainder is group b: work trees, the store and agent folders, where something may exist nowhere else or I did not compare. Nothing above 1 GiB is group c.

All sizes are measured with `du -k -x`. APFS clones are counted once per copy, so deleting frees less, possibly far less. The disk had 58 GiB free of 926 at 18:56. All rows are in `hub-space-worker-readiness-2026-12-31.tsv`.

| Area | GiB |
| --- | --- |
| `semio/.cache` | 27.8 |
| `~/.l` | 227.3 |
| `~/.local/share/semio` | 172.0 |
| `semio/.🧬semio/🦑️repo/🎫️tickets` | 9.8 |
| `/private/tmp` | 96.3 |
| `/Users/Shared/semio-store` | 197.1 |
| `/Users/Shared/semio-code-aside-2026-12-30` (partial: 807 of about 2,719 entries) | at least 43.8 |

## a. Made by our tools, can be made again, no program seen holding it, nobody's text

"Holding" is from one `lsof` of 15:16, more than three hours old at the time of writing. Check again before deleting.

| GiB | Last write | Path | Why |
| --- | --- | --- | --- |
| 1.9 | 22 08:35 | `~/.local/share/semio/round11/evidence/lane-qf9dfa6/release/build` | dependency or build output inside a trial folder |
| 1.6 | 30 21:51 | `~/.local/share/semio/capacity-run-trial-2128/m/.cache` | dependency or build output inside a trial folder |
| 1.6 | 30 20:22 | `/private/tmp/wpr52ymnku/m/.cache` | dependency or build cache inside a temporary tree |
| 1.6 | 30 20:21 | `/private/tmp/wpxpm3pyov/m/.cache` | dependency or build cache inside a temporary tree |
| 1.6 | 30 18:38 | `/private/tmp/wparl_i7oe/m/.cache` | dependency or build cache inside a temporary tree |
| 1.6 | 30 18:14 | `/private/tmp/wpx0xnncy8/m/.cache` | dependency or build cache inside a temporary tree |
| 1.6 | 01 01:00 | `/private/tmp/wpck52rlxn/m/.cache` | dependency or build cache inside a temporary tree |
| 1.6 | 27 22:45 | `/private/tmp/claude-501/s/790779856170/scratchpad/skel/home2/registry` | dependency or build cache inside a temporary tree |
| 1.6 | 27 21:50 | `/private/tmp/claude-501/s/790779856170/scratchpad/skel/home/registry` | dependency or build cache inside a temporary tree |

The nine shown: 14.9 GiB. All 28: 34.9 GiB. Open files looked at again at 18:57: none below any of them. A last write of "01 01:00" is a file dated in the future by a test (inferred).

Held now, so not in a although it can be made again: `semio/.cache/b/g` (5.9 GiB, mounted image) and `semio/.cache/b/t` (2.4 GiB, open by 15 `bun` processes).

## b. Ours, but something may exist nowhere else (or I did not compare)

| What | GiB | Why it is here |
| --- | --- | --- |
| `~/.l/3f08/st-agent-*` (19 trees of 8.0) | 152 apparent | work trees of landing agents: live plus an overlay; edits in them were not compared; no holder seen |
| `~/.l/3f08/pool-*`, `warm-*` | about 39 apparent | pool trees; a holder file may name a stage being tried |
| `~/.l/3f08/s`, `c`, `~/.l/oc-anew` | 15.2, 9.6, 6.2 | sealed trees of the checkout, per-lane trees, a hand-named trial |
| store `v1/blobs` | 99.4 | content store: may hold the only copy of saves |
| store `v1/snapshots` | 49.2 | worker snapshots |
| store `v1/tmp` | 16.8 | archives for workers; one of 17 GB was being written at 18:52 |
| store `v1/bootstrap`, `v1/fleet`, `mit-bestand-machine`, `sourcing-recovery-*` | 14.8, 10.0, 2.1, 3.1 | served to workers, fleet data, machine folder and a recovery image (not read) |
| `next-install` (named by you) | 36.9 | with `old-trees-2026-12-26` and `serving-fix`: 37.2 |
| `bounded-mirrors` | 30.8 | mirrors for tests, open by `bash` 91059; not compared |
| `git-measure` | 21.8 | a copy of a `.git`; objects not compared |
| `rce-logs` | 16.7 | measurement data, not reproducible identically |
| `lost-cache-index-2026-12-27`, `lost-all-2026-12-26` | 8.5, 2.5 | kept after a loss |
| `round11`, `crates-proof-src`, `trial-59-41` | 5.9, 5.5, 3.8 | evidence and source mirrors, not compared |
| `unsealed-*`, `overlay-hand-edits-*`, `unreferenced-contents-*`, `save-roots-*` | 1.8, 1.7, 1.7, 1.5 | kept texts |
| `/private/tmp/claude-501/s/*` (session scratchpads) | 77.7 | may hold texts of sessions; some caches inside are in group a |
| tickets folder | 9.8 | scripts, reports and inputs |
| `semio/.cache/f`, `b/p` | 4.3, 1.2 | runtime state (claims, runs, agents) and the cache server store |
| `/Users/Shared/semio-code-aside-2026-12-30` | at least 43.8 | code set aside |

### `~/.local/share/semio` by kind (top level, without `old-copies-2026-12-31`)

| Kind | Count | GiB | 
| --- | --- | --- |
| other folder (evidence, trials, mirrors, logs) | 533 | 125.0 |
| named by the coordinator | 3 | 37.2 |
| stage, stale since before 30 Dec (texts not compared) | 1236 | 3.5 |
| secured texts | 84 | 1.7 |
| stage, changed since 30 Dec, bases do not all fit | 1075 | 0.9 |
| rollback of an earlier day (not compared) | 707 | 0.4 |
| stage, bases fit live | 538 | 0.3 |
| rollback of today | 122 | 0.2 |
| single file | 651 | 0.0 |

Many files there are clones or links of the same content (inferred from how stages are made), so these sums overstate what a deletion frees.

## c. Not ours

None above 1 GiB in the areas read.

## Not checked or uncertain

- The code-aside folder: its `du` was ended by a SIGTERM at 19:12 (not sent by this reader), so only 807 entries were read.
- Stale stages, earlier rollbacks, mirrors, work trees and scratchpads: contents not compared with live, git or the store.
- Stage test: every path in `stage.json` `bases` compared by sha256 with live, between 18:52 and 18:54. Live moves, so the counts move.
- Holders: one `lsof` of 15:16, own processes only. Lock files under `~/.l` were not read.
- Hard links and shared clone blocks were not measured. The contents of mounted volumes were not counted (`-x`), only their image files.
- `du` of `~/.local/share/semio` and `/private/tmp` ended with errors (folders that vanished while being read; one folder without permission).
