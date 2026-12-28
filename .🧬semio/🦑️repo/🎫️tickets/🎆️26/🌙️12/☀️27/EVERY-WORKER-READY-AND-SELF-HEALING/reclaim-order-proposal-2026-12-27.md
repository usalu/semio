# 🧹 The emergency clean-up throws away the whole Rust partition: proposal

27 December 2026, 13:25. For main, lean-builds and remote-cache-exec. Read from the live code and m15's own log. Nothing changed on any machine, no code written.

## The limits today (`🕸️mesh/🧬️schema/🔣️.json`, `Policy.disk`)

| Free space | What happens |
|---|---|
| below 28 GiB (24 + 4) | normal clean-up: old images and cache trees |
| below 24 GiB | emergency: whole partitions `products`, `nx`, `diagnostics`, `rust` may go if nothing holds them |
| goal of both | 32 GiB (24 + 8) |
| below 4 GiB | critical: running repo processes may also be ended |

The limits are fixed numbers, the same for every disk size.

## m15 today

| Time | Free at the start | `rust` removed | Free at the end of the step | Everything else removed |
|---|---|---|---|---|
| 09:15 | not in the log | 4.34 | 18.2 | not in the log |
| 10:17 | 21.4 | 1.22 | 21.3 | about 0.1 |
| 11:20 | 14.4 | 4.06 | 15.0 | about 0 |
| 12:22 | 16.6 | 6.95 | 20.0 | about 0 |

- 16.6 GiB of Rust results removed in four rounds, and **no round reached even 24 GiB**, let alone 32.
- The gain is smaller than the removal (4.06 removed, 0.6 more free). Either something wrote at the same time or the space came back later; the log cannot tell.
- Now 21.3 free, so 10.7 are missing to the goal. The partition holds 2.6 now. Even if it goes, the goal stays out of reach.
- What the clean-up saw and kept at 12:22: placed image 9.0 (held), `p` 2.6 (held), `g` 1.3 (just written). Outside its reach: `.git` 17.3, programs, the user's files.
- So the goal cannot be reached on m15 with what the clean-up may touch. 97 GiB of that disk are not counted yet, so what would help is unknown.

## The fault in the order

A gentle step already exists: `rust-contents` removes from inside the partition only what is unheld and unwritten for 30 minutes, oldest first. But it is **step 12, and the removal of the whole partition is step 11**. When the whole partition goes, the gentle step has nothing left. It helps only when the partition is held. Step 11 also takes the largest first, without regard to age.

## Proposal

1. **Swap the two:** `rust-contents` before `repository-partitions`.
2. **Whole `rust` partition only when the disk is really about to run full:** below a new limit, not below 24. I suggest 8 GiB, twice the critical limit. All four rounds on m15 today (free 14 to 21) would then have kept the partition.
3. **Between 8 and 24:** first what nobody needs soon (old units, versions no longer accepted, partitions set aside by the build, never `.cache/f/lost`), then the partition's content by age, at most half of it per round.
4. **Say when the goal is out of reach:** if what may be removed is less than what is missing, take only the old things and report once "the goal needs X GiB, only Y can go; the largest others are …". Today it tries every hour.
5. The 24 GiB for accepting work stay. This is no weaker guard: a machine below 24 still takes no heavy work.

**Price:** a machine between 8 and 24 GiB stays there until somebody makes room, instead of briefly gaining 1 to 7 GiB. m15 did not get over 24 that way either.

**Open, for lean-builds and remote-cache-exec**
- Does the content list of `rust-contents` (build sessions, target sessions, unit lanes) cover most of the partition? The unit store `.cache/b/r/m/u/e` is not in it. If that is the big part, step 3 needs an age rule there, and it is yours.
- Does removing units inside the image give the space back to the disk at once, or only after the image is compacted? If not at once, step 3 gains nothing by itself. Must be measured before anybody builds this.
- Is 8 GiB enough for the largest single build step?

**Tests it would need:** m15's four rounds as a fixture (partition kept at 14.4, 16.6 and 21.4; removed at 7), the order of the two steps, and one report instead of an hourly try.

## Addition 13:28, after lean-builds' answer

**What is settled**
- The unit store `e` needs no rule: 0.02 of 19.0 GB on the hub. 98 % are build lanes in `u/l`, which `rust-contents` covers. (No figure for `e` from a worker.)
- lean-builds accepts 30 minutes unwritten and unheld, oldest first, for the lanes.

**A second fault: the gentle step would see every lane as just used.** `rust-contents` takes a lane only if both the lane folder's own time and its newest file are older than 30 minutes (`🧽️reclaim/🟨️.mjs`, lines 229 to 238). The size measurement rewrites `lane.size` in every lane, which renews both. Measured on the hub at about 13:25:

| Lane | By the rule's times | Without `lane.size` |
|---|---|---|
| p10e06 | 11 min | 8.9 h |
| p166f1 | 11 min | 26.6 h |
| p18bda | 11 min | 8.8 h |
| p230ef | 11 min | 8.8 h |

So swapping the steps is not enough. The age of a lane must come from its newest file **without** the bookkeeping files, and the folder's own time must not count. The list exists already: `coldFiles` in `🗃️unit-cache/🧹️gc/🔮️growth/🔣️.json`. The fixture needs a lane with a fresh `lane.size` and old contents (removed) and one with a fresh build output (kept).

**"Half of the partition" is not possible with whole lanes on a small worker.** The six largest entries of m15 lie in one lane (`pcbed9`), those of m02 too (`pb592d`). Whether there are others is not known. With one lane the gentle step keeps everything or removes nearly everything. Finer steps (by package inside the lane) would need lean-builds' own collector.

**Kind of storage (inferred from the reported capacity, which only images have):** `r` on m07 is an image of 8 GiB; on m15 and m02 it has no capacity, so most likely a plain folder. Then nothing has to be compacted on m15, and lean-builds' test matters for machines like m07.

**8 GiB stays a guess** until somebody measures the disk peak of the largest build step.

**Suggested order:** first the report "the goal needs X, only Y can go" together with no removal of `rust` above the new limit; then the age rule without bookkeeping files and the swap; the limit itself after the measurement.

## Addition 13:29, after remote-cache-exec's answer

- **Agreed:** gentle step first, whole partition last, one report instead of the hourly try.
- **New condition for step 2:** the whole partition never goes while a build uses it, shown by open files, held locks or a lease. By reading the code (`🚨️emergency/🟨️.mjs`, `emergencyPlanV1` and `emergencyCollectV1`): open files, working directories and leases are checked already, and anything unknown means "keep". Not covered: a build that at that moment has no file open and no lease, and a held lock whose owner has no file open there. Below 4 GiB the clean-up may also end the repo's own processes and then take the partition; whether that exception stays, main decides. Test: a running build between two compiler calls keeps its partition.
- **8 GiB:** 5,448 single Rust units offloaded by the hub: median 45 MB, 99 % 454 MB, largest 641 MB (inputs plus outputs). Far below 8 GiB, but without Cargo's intermediate files, the linking of large tests and optimised builds. So the limit is to be set only after the free space was measured during a few full builds on one worker.
- **Unit store `u/e`:** belongs to remote-cache-exec, which has a retirement for old units and writes an age rule if the store is large on workers. Its size there cannot be read from here: the partition report names only the six largest folders, and the remote listing does not show `.cache`.
