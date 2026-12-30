# Retention repairs (1, 2, 3 and 5 live since 23 December; 4 waits for a Rust round, turn 14 or with turn 6/7)

`patch -p1` from the repository root. 1 to 4 share no file; 5 builds on 1. 1, 2, 3 and 5 are applied to the live tree and their tests ran there; 4 ran in a scratch overlay only.

| Patch | Law | Tests |
| --- | --- | --- |
| `1-generation-soundness.patch` | A bound `node_modules` directory is compared with what the sealed installed-paths ledger recorded for it, not with "not empty". | red 51 pass / 3 fail, green 54 / 0, live-links test included |
| `2-captures-by-use.patch` | A capture stays only while a live process holds it, a live queue step names it, the caller keeps it or it was used within 1 h. No count, byte or free-space rule. | 62 pass, 6 fail; the same 6 names fail on the live tree |
| `3-image-compaction.patch` | `gc --reclaim` (what the disk watermark starts) and `gc --idle` return free blocks of fixed images: exclusive lease without waiting, detach without force. | 4 pass, fake image port; no real image touched |
| `5-sweep-soundness.patch` | The installer's sweep asks the same rule (`unreplacedDependencyGenerationsV1`): no finished superseded generation goes while the current copy is damaged. | red 3 / 1, green 77 / 0 (6 files) |
| `6-compaction-wiring.patch` | Live fix of 3: it read `imageSlack.servingProfiles`, which the schema no longer has, so every `gc --reclaim` would have ended in a TypeError. Now every declared partition; port outcomes typed. | green 6 / 0, the planner test goes red when a limit leaves the schema; type check of the changed lines clean |
| `4-previous-checkpoint.patch` | `state.ckp.prev` and `state.wal.prev` go once the present checkpoint is 1 h old and reads back whole. TypeScript and Rust. | TypeScript 15 / 0; Rust parsed by rustfmt only, not compiled |

## Order with other patches

- `dependencies-ensure` (`apply-links.py`, `apply.py`) is live. Patch 1 is made on top of it.
- No pending patch that applies on the live tree today stops applying after these four (checked one by one in a scratch copy).
- `short-capture-names.patch` does not apply today. Its rebase meets patch 2 in `pruneCheckoutBaseV1` (stage record lines, receipt digest guard) and in the retention tests. **Turn 14:** `short-capture-names.patch` needs that rebase onto the live tree (patch 2 included) before it goes in.

## Decisions

- **Generations without a record stay (unknown).** A lock file lists packages, not where bun hoisted them; judging by it would mean re-implementing hoisting. Only current generations are judged, and all six have a ledger that matches them exactly today.
- **Captures of installed generations are not kept.** A rebuild captures the live tree again; the old release only selects the native file reader. A running install holds its capture by pid.

## What these do not reach

- Watermark runs pass `--host`; where `dependencies` is a host-kept area they skip the collector of patch 1. Plain `gc` and `gc --idle` run it.
- Watermark runs end with exit 75 until `exit-75` is applied, so patch 3 is not triggered by the watermark before that.
- `compactArguments` and `compactMinimum*` in the watermark policy are still read by nobody.
- The replica daemon runs old code until it is restarted.

## Read-only plan, 23 December about 00:30 (free: 14 GiB)

| Part | Today | After the next install |
| --- | --- | --- |
| 1 generations | 0 (retire list empty) | up to about 7.4 GB, see below |
| 2 captures | about 1.4 GB (`c/b6b0c12a5499`, holder pid dead) | only the build root and captures in use remain |
| 3 images | about 2.2 GB (`x/p-16c1dec9`: 6,072 MB allocated, 3,835 MB used, no open files) | whatever builds free inside the image |
| 4 checkpoint | 264 MB (`state.ckp` reads back, generation 9199) | 264 MB again after each roll, for 1 h |

- **Part 1:** on the live code `07c2`, `7af7`, `9b2b`, `a86a` are pinned `checkout+unreplaced` and `a9e7`, `ba27` carry `unreplaced`. With the patch `unreplaced` is gone, so the current copies are judged sound. `07c2`…`a86a` are still pinned by links in the checkout (5,973 MB), `a9e7` by their borrowing (1,447 MB). They go only when those links go.
- **Part 2:** with less than 20 GiB free the old rule would also drop that capture at the next capture. The difference is that free space and count no longer matter.
- The unfinished generation `d7a6` (1.7 GB in the last plan) is already empty; nothing of it is counted here.

## Compaction run, 23 December 00:49

`repo cache gc --reclaim=1 --area=rustc-ice` (empty area, so only the compaction), in a gap between two replica builds, exit 0. `x/p-16c1dec9/fixed.dmg`: 6 072 107 008 -> 3 895 635 968 bytes on the host (2.03 GiB back). Host free: 16.46 -> 18.47 GiB (19.83 GB).

## What would compact an image by itself

Only the disk watermark. `gc --idle` also compacts (first pass after 10 min, then hourly), but its loop lives in the remote-execution sidecar roles `agent` and `cache`, and neither runs on this machine; `compactArguments` in the watermark policy is read by nobody. With `exit-75` applied, every watermark `gc --reclaim` that is not cancelled ends with the compaction step. The watermark starts a soft run below 25 GiB free (it asks up to 26 GiB, see `../pressure-rules.md`) and keeps the soft level until 29.5 GiB, and a hard run below 13.5 GiB; after a run it waits 30 s (freed at least 256 MiB) or 5 min (hard: 5 s or 15 s), longer after futile or failed passes. Each image is compacted at most once an hour, needs at least 128 MiB of unused allocation while the host has less than 48 GiB free (else 1 GiB and twice the used bytes), and is skipped while anything holds it (the replica daemon builds about every 5 min). So `p-16c1dec9` would have been compacted within about an hour of getting 2 GB of unused space, as long as free space was below 29.5 GiB; above that nothing compacts it, ever. It did not happen because every watermark run ends with exit 75 (49 passes in a row on 23 December).
