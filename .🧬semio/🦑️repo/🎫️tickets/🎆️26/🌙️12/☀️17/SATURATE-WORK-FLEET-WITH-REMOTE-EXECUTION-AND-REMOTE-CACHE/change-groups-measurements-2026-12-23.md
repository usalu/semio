# Change groups: measurements (23 December, hub, two scratch daemons, binary b39454b6)

30 changes of 3, 25 and 120 files, other files changing all the time. `change-groups-stress*.ts`.

| How the change was written | left as one set | receiver saw a part | visible on the other side p50 / p90 / max |
|---|---|---|---|
| plain, 100 ms between files (like an agent's edits) | 2 of 30 | 29 of 30 | 3.1 s / 13.2 s / 15.4 s |
| plain, all at once (like a landing today) | 24 of 30 | 19 of 30 | 1.0 s / 2.2 s / 4.7 s |
| through a group | 26 of 30 | 15 of 30 | 0.9 s / 1.5 s / 1.5 s |

- "Saw a part" includes the milliseconds in which one set is being applied: files are swapped one by one. Only the next binary can change that.
- Guard dry run over the 3,877 source files changed in live in 12 hours: 24 would be held (0.6 %), sampled ones name files that are absent; 16 ms per file on average.
- Before, from the ticket: the four stops with known times lasted about 29, 17, 14 and 10 minutes. After: to be measured once the stage is live.
