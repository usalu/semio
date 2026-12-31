# 🔏️ "The lease directory cannot be read" on g1-m07 (31 December, 22:30)

**Answer.** Not a lasting fault. The dry run of 22:17 said so for all four partitions; two more at 22:26 and 22:27 read the leases well and would have freed 4.24 GiB.

## Read

`🚨️emergency/🟨️.mjs`, `emergencyLeasesV1`: one single file or queue folder that cannot be read makes ALL leases unknown, so everything is kept. It asks which lease files are open, then reads each. If one goes in between, the answer is `null`.

- Ruled out: the open files as a whole could not be read. Then the reason would be `holders-unknown`, which is judged first.
- The kind of store is the same as on g1-m20 (plain folder), where the class works.

## Inferred

Such a file or queue went away in the moment between listing and reading, which is normal with seven waiting requests. Not seen directly: the folder is closed for the listing verb.

## Cure (proposal)

(Replaced by the rules under "Decided".) A file that is GONE (`ENOENT`) holds no lease: skip it, or list and read again once. Every other error stays "unknown". Test: one lease file and one queue that vanish between listing and reading.

## Runs of tonight

| Mac | Run | Result |
|---|---|---|
| g1-m20 | 22:19 dry, four classes | cancelled at `build-outputs`; `leaked-images` and `overlays` 0 |
| g1-m20 | 22:23 dry, partitions | 2.99 GiB possible |
| g1-m20 | 22:25 real, partitions | 0: a live process held the files again |
| g1-m07 | 22:26 and 22:27 dry | 4.24 GiB possible |
| g1-m07 | real | not run: 12.7 GiB free by then |

## Decided (coordinating session, 22:35)

A stage for the next mesh release, tests on 1 January. Rules:

1. Skip only what is gone (`ENOENT`).
2. Then list once more: a file may have been replaced, a lease handed on under a new name. A lease that appeared meanwhile counts as living.
3. Every other fault (unreadable, broken, no right) keeps everything, as today.

A test for each of the three.
