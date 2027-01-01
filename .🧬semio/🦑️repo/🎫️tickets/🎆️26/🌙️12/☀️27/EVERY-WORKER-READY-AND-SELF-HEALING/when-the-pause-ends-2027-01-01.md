# What the healers would do when the pause ends, 1 January 2027, 15:13 and 15:29

Read in the code of the healer and calculated at 14:05 with its own planning functions and the real values of all nine Macs (`what-would-the-healers-do.mjs`, writes nothing).

## The five silent Macs (pause ends 15:13:14)

| Mac | After the pause | Lies there now |
|---|---|---|
| **g1-m05** | order `adopt-store` by g1-m08 or g1-m15 | **an order `adopt-store` since 06:01:06, twelve minutes before the pause began** |
| **g1-m04** | order `adopt-store` by g1-m18 or g1-m12 | none |
| **g1-m13** | order `adopt-store` by the hub or g1-m03 | none |
| g1-m09, g1-m19 | nothing (not enrolled with an entry) | none |

`adopt-store` IS A RESET: the boot program writes the same marker as `rebaseline` (`.cache/f/boot/rebaseline.json`) and starts receive-only. It waits in the store and runs when the Mac comes back. Until the pause such orders were written about once an hour. Of g1-m05 about 16,200 files were listed as unsent; only about 190 texts are secured.

## The nine Macs whose sync is off (pause ends 15:29:13)

| Action | Where | What it does |
|---|---|---|
| `collect-disk` | all nine (all below 24 GiB) | clears rebuildable stores; below the critical limit of about 4 GiB it also ends builds of ours |
| `end-orphans`, before that | g1-m08, g1-m12 | ends left-over helper scripts of ours from a closed list, nothing of the person's |
| `resume-agents` | wherever a program is stopped | wakes it after 25 s |

No restart, no reset, no new code, as long as their sync program gives a sign of life: it does on all nine.

## Does "sync off" protect?

- Against being switched on: YES. All nine are marked `deliberate`; the healer never switches such a pause on.
- Against a reset: NO. The planning does not ask whether the sync is off. What protects is only the sign of life. If it is missing for 10 minutes (`restart-wedged`), a restart follows at once and, if it stays so, a RESET five minutes later. A full disk or an overloaded Mac can cause that. g1-m22 hangs on this alone: its health record is 8.8 days old, only the beat is fresh.
- On g1-m02, m08, m12 and m22 a reset is open already, so there a restart alone is dangerous.
