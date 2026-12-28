# 🌊️ When a silent machine starts to publish: what happens, and how the hub takes it back

27 December, 22:20. For g1-m01, g1-m02, g1-m06, g1-m13, g1-m17 and g1-m20. Read from code and journals, tried only on invented data; no worker was touched.

## 1. What the hub does with such a wave

**Measured on 34 earlier waves** (a machine silent for 12 hours or more, then 150 entries or more within an hour; `waves.py`): most entries are new paths or changes that name the current version as their base, and the hub takes both in directly.

**The closest example: g1-m10 this morning, 04:11, after 78 hours** (`m10-wave.py`, first 90 minutes):

| Entries | Number |
|---|---|
| changes to files that existed | 1,071 |
| of these, name the current version as their base | 1,054 |
| somebody else had changed the file during the silence | 400 |
| of these 400, keep all lines the others had added | 297 |
| **of these 400, drop lines the others had added** | **103** |
| of the 103, name the current version as their base | 87 |

**So the base is no proof.** By reading, a machine that receives but does not publish keeps its own edited file and may note the newer version as "seen"; later it names that version as its base although its text was written on an older one. No rule that looks at the base can catch these 87, today's not and the one in `held-base-stage` not either. Dropped lines are not always a loss: the author may have removed them on purpose.

| Kind of entry | What the hub does today |
|---|---|
| New path | taken in |
| Base is the current version | taken in, even when newer lines are missing |
| Base is an older version, the current one is 15 minutes old or older | held, and taken by itself after 6 hours |
| Base is an older version, the current one is younger than 15 minutes | taken in |
| No base, or one the hub does not know | taken in |
| Deletion of a live file | taken in; 6 in g1-m10's wave |
| A file that was deleted meanwhile | sometimes comes back; 2 in g1-m10's wave |

**Striking things like g1-m21:** a wave alone does not do that; it needs a Cargo command on a machine that is behind. `members-back.py` watches for it.

## 2. What we can do at the hub within minutes

1. `six-alarm.py` checks every 10 seconds and names the first entry of one of the six.
2. `wave-back.py <machine> <time>` shows what it would do (about 50 seconds on the loaded hub).
3. The same with `--write` puts everything back that the machine sent since that time.

What stays: new paths nobody else ever had, texts somebody else has changed since, and the machine's own list of blockers. What is only named, never written: everything below the start program, the helpers and the holds.

**What it cannot do**
- It does not stop the wave. It has to be run again until the machine is quiet; a file the machine edits again comes again.
- Other machines take the wave in as well, and get the way back like any change, a few minutes later. In between a build there can fail.
- Correct work of that machine goes back too. Both texts are saved in `~/.local/share/semio/wave-<machine>-<time>/`, and it can be merged from there afterwards.
- "No rival" for a new path is judged by the journals only: an unsent version on another machine is not seen.

## 3. Tried

`wave-back-test.py`: 15 invented cases, among them an old base, no base, a deleted file that comes back, a deletion, a text passed on by a third machine, a guarded path, a text missing in the store and a file that moves while the script runs. All right. A dry run on real entries (g1-m21 since 19:30) found two mistakes in the first version, both corrected and now among the cases. **It has never written on the real checkout.**

- 28 December, about 01:14: g1-m06 restarted again (the whole Mac, reason unknown; before that at 21:36). Replica runs since 01:14:55, still `unsealed`, publishes nothing.
