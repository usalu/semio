# 📉️ Three machines with a large file event service: hub, g1-m10, g1-m02 (29 December, 15:55)

**In short:** no program of ours is on the three and missing on the healthy ones. The one difference that stands out is git's own monitor: 8 of 13 healthy machines have a large one (91 to 218 MB), none of the three ill ones. That may be a consequence, not the cause. **One command with a password, run BEFORE the restart, could name the listener.**

## A trap in the numbers
Below 4 GB the reports show only the part of the service that is in memory (`others`); from 4 GB on they show the whole, compressed part included (`daemons`). g1-m02 at 15:49: 2.6 GB in memory, 4.9 GB whole. So "2.3 GB at 15:11, 4.9 at 15:50" compares two different counts. What is certain for m02: the whole crossed 4 GB between 15:39 and 15:44, 4,647 MB at 15:44, 4,866 at 15:49: about 2.6 GB an hour, from two points only. When it began cannot be seen. A healthy machine may have up to 4 GB as well without our seeing it, but none has more than about 70 to 180 MB of it in memory.

## Compared (reports 15:14 to 15:51, metrics since 12:30)
| | Ill | Healthy |
|---|---|---|
| Our sync, healer, power, status services | all three | all |
| Hours our sync has been running | 17, 55, 126 | 5 to 126 |
| Program servers of agents (`dev mcp stdio os`) | m02, m10 many, hub not seen | nearly all |
| ChatGPT | m02, m10; not among the hub's largest | all but m14 |
| GitKraken | hub | m03 |
| **git's monitor among the larger programs** | **none** | **m06, m11, m14, m15, m16, m17, m18, m21** |
| Compressed memory jumps at 12:50 to 13:10 | m02 yes | m03, m11, m17 too |

- On m02 nothing fitting was still running that had started between 14:30 and 15:15; what started and ended again is not recorded.
- On the hub git's monitor runs but stays at 8 MB and used 5 seconds in its first hour: it gets hardly any events.

## The way to an answer
macOS shows the listeners of the service only to an administrator. This command only reads. It has to run BEFORE the restart, because the restart wipes the evidence. Not tried here:
```bash
sudo lsmp -v -p $(pgrep -x fseventsd) > ~/Desktop/fseventsd-listeners.txt
```
Best on g1-m10 and on one healthy machine (g1-m17), then we compare the two lists.

## `dev browser-describe`: looked at and dropped as the only cause (15:57)
- It runs or ran at the same time on the healthy m06 (since 15:30), m15 (15:34) and m18 (15:48), and `components describe` on m11, m16 and m20, all with a small service.
- It CAN open watchers: every compiler run of ours watches the folders of its source files while it compiles, one watcher per folder, with an upper bound. They are closed at the end (read, not tried). That holds for every Cargo build on every machine.
- So it can add to the load, but does not explain why three machines are ill and thirteen are not.
