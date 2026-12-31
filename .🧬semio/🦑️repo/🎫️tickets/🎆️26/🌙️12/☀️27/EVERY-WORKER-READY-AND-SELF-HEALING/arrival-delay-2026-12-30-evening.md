# ⏱️ How late landings arrive on the workers, 30 December 2026, 21:10 to 21:14

Measured with `arrival-delay.py` (11 files published 19:33 to 20:30) and `files-lacking.py` (all 66 files published 19:30 to 20:00 that are still the newest). "Inferred" is marked.

| Machine | Of the 66 from before 20:00 still lacking | Those that came: minutes | Last turn, of it sending | Waiting to be written |
|---|---|---|---|---|
| m16 | 0 | 0 to 1.3 | under 1 s, 0 | 0 |
| m07 | 0 | 37 to 61 | 132 s, 81 | 2,317 |
| m21 | 19 | (see note) | 97 s, 88 | 1,315 |
| m10 | 30 | 10 to 40 | 288 s, 274 | 915 |
| m15 | 42 | 49 | 232 s, 204 | 941 |
| m18 | 43 | none measured | 278 s, 244 | 1,622 |

Note: a file that lay there earlier with the same text counts as "own"; its write time says nothing.

- **Late, not lost.** The machines publish the first 256 names of what waits, sorted by path. On m10, m15 and m21 files of 19:34 stand there, 100 minutes after they were sent. The missing source files come later in the alphabet and are not in the shown part, so that they wait too is inferred. The proof is their arrival; measured on until 22:15.
- **Why the oldest wait longest** (read in the source, `apply_key`): what waits is written newest first. As long as new files come faster than one turn writes, the old ones stay at the back. That is why landings are there "partly, in no fixed order".
- **Not the restart of the hub's sync.** The files that lack longest were sent at 19:33, 46 minutes before it.
- **Known cause:** the turns go into sending. 85 to 95 % of the last turns of m10, m15, m18 and m21; each of them goes through 6,000 to 31,000 files of its own every turn (`publish … of …` in the machines' reports).
- **New since this morning:** m10. At 06:50 it had nothing waiting and was on time; now it is among the slow ones. What gave it about 6,300 files of its own to go through I do not know.

## A vicious circle in the installed sync program (21:20)
- **Measured** in the logs of m03, m07, m10, m15, m18, m21: beside every turn of more than 120 s stands "The replica resumed (gap)": 76 of 76. Beside shorter turns: 19 of 166. On m02, m11 and m16 (turns of seconds) it does not appear at all.
- **What it means** (read): the sync takes a turn of more than 120 s (`resumeGapMilliseconds`) for a sleep of the machine. After a sleep it no longer trusts its own waiting files and has to prove for each that it is not an old copy.
- So a long turn makes the next one long as well (inferred: how much time that costs is not measured). It explains why a machine that has once become slow stays slow.
- **The cure is on live already:** `turn_gap` in `🏃️daemon/🦀️.rs` takes the time a turn spent working off the gap. It came with the commit of 25 December; the workers' program is of 21 December. It is in `next-binary-rounds-stage` too.

## What m10 sends (answer to the main session)
- Sent since 19:15: 151 files. Ticket notes, source below `💻️os` (renderer, canvas), and the plug-ins draw and stdio. **Work of people and their sessions, no git objects and no build output.** A relief landing could therefore take only what is already the same on the hub.
- They are old: at 20:00 to 21:14 it sent changes that had waited 9.2 to 9.7 hours, so since about 11:33. From 12:00 to 16:30 it sent nothing at all. So the pile comes from that standstill. Why it stood still I do not know; by the main session's word it is only noted, no full listing tonight.
- What the whole number (about 5,200 of 6,300 in its report) consists of no record says; it would need a full listing of m10. Not done.
- It also checks the new 9.3 GiB git pack itself, 128 MiB per turn.
