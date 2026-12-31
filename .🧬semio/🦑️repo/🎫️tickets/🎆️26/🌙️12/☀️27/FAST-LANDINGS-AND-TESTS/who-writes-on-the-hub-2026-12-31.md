# ✍️ Who uses up the disk of the hub (31 December 2026, 00:35)

**No single culprit is proven. Free disk fell from 35.16 GiB (23:52) to 32.33 GiB (00:24) and has been stable since (32.35 at 00:26, 32.38 at 00:28).** At the same time 50 old test copies were cleared (1,951,926 entries), which gave nothing visible back: they share their data with live.

## What was measured
| What | Result | How |
|---|---|---|
| Bytes written by our processes, 60 s at 00:10 | 556 MiB, while free disk fell by 97 MiB | `who-writes.py` |
| of these the Claude app | 329 MiB/min, 180 GiB since its start | it copies the git index of 54.6 MiB into `git-shadow/scratch` again and again and overwrites it; the folder holds 55 MiB, so it does not use up the disk, but it does load it |
| `bun` programs / git / rustc and cargo | 138 / 34 / 35 MiB/min | same |
| New files of the last hour | `.cache/f` 0.87 GiB (of it 0.58 for two copies of `state.ckp`), store 0.07, Claude 0.05, others under 0.03 | by birth time; `.cache/f`, `~/.l/3f08`, the store, `~/.local/share/semio` and the scratch folder not searched whole |

## Probable users of the 2.8 GiB
- The compiler volumes are image files that grow with a compile and do not shrink by themselves: `.cache/b/g/fixed.dmg` 4,431 MiB (changing now), `~/.l/3f08/x/p-16c1dec9/fixed.dmg` 2,092 MiB (last changed 30 December 23:22). Their earlier size is not known.
- The lasting test copies: turn-1 and turn-8 have 26,000 files each, turn-0, 2, 5 and 6 more; mine of tonight. They cost metadata, not data; not measured.
- Swap: five files of 1 GiB, the newest of 30 December 02:58, so not of tonight.

## Proposal
Measure free disk and the sizes of both images once a minute through one night; then the share of the compiles is known. The images could be compacted after a night of compiles (not checked how; needs the volume unmounted).

Search over three hours (ended 00:33): about 2.3 GiB of new files in all, `.cache` 1.39, `~/.l` 0.28 (my pool copy, being cleared), store 0.27, others less; `.cache`, `~/.l`, the store and two more were not searched whole within 4 minutes each. A measurement runs until 08:00: `🗑️generated/disk-night.tsv` (time, free MiB, image of the main compiler volume MiB, second image MiB, swap used MiB).
