# 🚨️ The publish alarm of 30 December and the relief

Written 31 December, 04:42, from `relief.log`, `rounds-evening.tsv`, `publish-alarm.out` and the hub's journal.

**The alarm did not watch the relief, and `relief.py` had landed nothing for almost five hours when it rang. That the hand-landed relief stages slowed the machines for a while is possible and not shown.**

| Time, 30 December | What | Source |
|---|---|---|
| 17:01 | last landing by `relief.py` (3 files, a follow-up) | `relief.log` |
| 17:39 to 18:59 | it only waits: machines have 460 to 1,734 entries to take in | `relief.log` |
| 18:59 | its last line; its table of rounds ends at 19:08 | `relief.log`, `rounds.tsv` |
| 21:14 | the alarm starts, watching the landing `verify-pack` | `publish-alarm.out` |
| 21:16 to 21:57 | eight stages of waiting ticket files are landed, not by `relief.py` | rollback folders, `relief.log` |
| 21:10 to 21:50 | the hub sends about 1,100 files; in the 40 minutes before it was 285 | hub's journal |
| 21:50 | ALARM: the `publish` step over half longer on g1-m03 (35 to 66 s), m10 (155 to 235 s), m15 (204 to 317 s) | `publish-alarm.out` |
| 22:06 | the relief is held | `report-2026-12-30-evening.md` |
| 22:21 to 23:38 | nine more such stages are landed (modules, tickets, code) | rollback folders |

**What speaks against the relief as the cause**
- g1-m15 already needed 244 to 374 s a round from 20:30 to 21:09 (middle of each ten minutes), before the first of those stages. The alarm's own before-value for it (204 s) was a low stretch.
- After the landings from 22:21 to 22:40 the three machines did not rise like that; their rounds stayed below those of 21:50.
- g1-m16, which takes in the same files, stayed at about 1 s all the time.

**What remains possible:** about 1,100 files in 40 minutes went to machines of which most already had 900 to 2,700 entries to take in. That can have lengthened their rounds. From 23:20 to 23:30, just after a landing of ticket files at 23:16, the rounds of all six slow senders were longer for ten minutes, though below the level of 21:50. No page clears the hold; I found none either.

## What is different since 31 December, 04:41

| | Before | Now |
|---|---|---|
| Ticket files, new | landed by itself | the same: at most 100, ten minutes apart, after `vet-held.py` |
| Later edits (`follow-up.py`) | any file it had brought in, code too | only ticket files that came in with a stage of ticket files |
| Code, manifests, tools | new code stages were built and named in the log; edits to code landed | never landed; each stage is a row in `relief-told.jsonl` with files, crates and the gap it closes |
| `night-grants.txt` | six stages | empty |
| Limit on the rounds, all 24 hours | none | it ends when a sending machine's round rises above 240 s, or two rounds of g1-m15 in a row above 450 s; it waits for a running landing, leaves a row `ended` and is not started again by itself (coordinating session, 31 December) |
| Only stages with fewer than 300 entries waiting at every sender | yes | yes |

**Limit:** a stage of code names its crates by the nearest `Cargo.toml`. Whether they compile is not checked by it.
