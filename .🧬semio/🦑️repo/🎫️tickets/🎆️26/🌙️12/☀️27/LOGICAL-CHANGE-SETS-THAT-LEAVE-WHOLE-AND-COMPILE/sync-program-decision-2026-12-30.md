# New sync program: what you decide, state 30 December 2026

> **Not ready: it can still replace a person's unsent text without a word.** (State 30 December, 23:41)
> 1. It compiles, but of 306 long test cases that ran 22 are red; one of them shows exactly that loss. Two faults in the new rules are mended in the text, not yet run.
> 2. It is being checked whether the speed part can be taken out as a program of its own that changes no rule about whose text wins. That one would come to you first.
> 3. Nothing is asked of you tonight, and nothing is installed, approved or published.

**No yes is asked for yet.** This page replaces the state table of `native-candidate-for-the-user.md`; that page keeps the background.

## The question, once it is ready
May g1-m14 run the new sync program for some hours, installed by hand with one command? All holds stay, nothing is published, and no source file of it goes live before every machine runs it.

## The strongest reason, measured tonight: one large file stops all others
**While a Mac copies a large git pack, it writes no other file it receives.** On 30 December the hub sent a new pack of 9.3 GiB. g1-m18 wrote nothing for 95 minutes and then caught up; g1-m15 has written nothing since 20:36 and was still copying at 22:25. Whoever works there keeps old texts without being told. No file is known to be lost.
- The next pack of this size is probably more than two weeks away. A small one (20 to 90 MB) comes about once a day and does the same for a short time.
- **The repair is written, not yet compiled or tested** (`next-binary-pack-stage`, on top of this program). Details: `a-pack-stops-every-other-file-2026-12-30.md` in EVERY-WORKER-READY-AND-SELF-HEALING.

## The second reason, measured on 30 December
**One question to git decides over every new file of a round.** The installed program asks for the names of all files in the whole history and waits 10 seconds at most. Without an answer in time all new files stay on the machine; the edits that name them leave. The question grows with every commit, so this gets worse by itself. The new program asks only for the files concerned.

| 48 hours, ten-minute slots with at least one sending | edits | new files |
|---|---|---|
| g1-m18 | 214 | 14 |
| g1-m07 | 140 | 14 |
| g1-m21 | 248 | 101 |
| g1-m10 | 175 | 145 |

g1-m21 and g1-m18 make up 377 of the 571 half sets that lasted longer than a minute. How long git takes for each of the two questions is being timed on the hub; the ratio comes here. **A larger cache for git (`core.deltaBaseCacheLimit`) could be a bridge until then, not the cure.** It is not set anywhere, and nobody sets it before the main session has decided.

## What it changes for half-sent changes
| Today | With this program | Only with the version after it |
|---|---|---|
| A new file waits for the answer of git's history, sometimes for hours; the file that names it leaves at once | A new file waits at most two rounds, then it leaves, unless the fleet deleted it or it is older than the last commit | |
| A round can take 6 minutes; until then nothing else leaves | Small steps of about a minute | |
| A held edit can be replaced by an incoming version | The edit stays or is merged | |
| Files leave one by one | the same | A set leaves only whole, and only after its package compiles |

So this program removes the main cause of half sets, not every half set. The last row is written as `change-groups-engine-stage` (11 files). It was never compiled, and 7 of its 11 files overlap this program, so it is rebased after the first machine runs well.

## Still missing in this program: work that was never sent can be set aside

**Why it matters: when the sync restarts by itself, it sets a file aside that nobody ever got, if that file is older than the fleet's version.** The old text is kept on that machine only, and nobody is told. The installed program and this new one have the same rule (`rebaseline_edit_verdict`, read on 30 December). It should be repaired before the program goes to a machine with unsent work, above all g1-m12, whose sync is off.

- The repair was written and tested on g1-m03 on 21 December and never left that machine (`older-version-wins.patch`): an automatic restart keeps every file the fleet never got; only a restart a human ordered may set it aside.
- Not proved: that this rule caused the 4,487 set-aside files on g1-m03 in the night of 27 December.
- Two smaller ones of the same kind belong here too: a machine with sync off still shares a snapshot of its code, and a restart in the middle of a change set forgets the set.

## A long turn is taken for a sleep (30 December, 21:20, worker-readiness; ordered by the main session as a point of its own)
- **Measured** in the logs of m03, m07, m10, m15, m18 and m21 with the installed program of 21 December: beside every turn of more than 120 seconds stands "The replica resumed (gap)", 76 of 76; beside shorter turns 19 of 166. On m02, m11 and m16, whose turns take seconds, never.
- **Read:** the program counts the time since its last turn as a gap from 120 s on (`resumeGapMilliseconds`), also when it worked all that time. After a gap it proves its own waiting files anew. So a long turn makes the next one long, and a machine that is slow stays slow. How much time that costs is not measured.
- **Cured in this program:** `turn_gap` in `🏃️daemon/🦀️.rs` takes the time worked off the gap. It came to live with the commit of 25 December, after the installed program. The rule has a unit test with shared vectors (`🧪️tests/turn-gap.json`).
- **The case in the scratch trial** (case 11 of `base-trial.py`, change-sets, 22:20): B gets thousands of new files at once until one turn really works longer than 120 s. Today's program must say "resumed (gap)", the repaired one must not. My first proposal, to stop the process for 125 s, does not work on the hub: it was woken after 22 and 29 s (measured by change-sets; by whom is not proven).
- **Not covered by it:** that a real sleep is still noticed. That rests on the unit vectors and on reading (time worked from `Instant`, time passed from the wall clock). There is no way to make such a gap without a signal: the program's own pauses end at 30 s.

## State
| Step | State |
|---|---|
| Text, round 3 (78 files, `next-binary-rounds-stage`) | closed; on 30 December, 05:16, none of its 78 base files had moved on live |
| Compile with tests | see "Results" |
| Long scenarios (304; on 29 December 270 green, 22 red, 12 left out) | see "Results" |
| Counter-proofs, scratch trial with two programs, memory | not run |
| On a real worker | never run |

## Order of the steps that are left
1. `short-round.sh <logs> 3`: compile (at most 30 minutes, one hub slot).
2. The test programs it leaves, each on its own, the new cases first.
3. `make-counter.py` and the same tests: each new test must turn red without its rule.
4. `next-binary-trial.sh`: release build and `base-trial.sh`, 15 result rows, in a sandbox that can write only to its scratch folder.
5. `memory-trial.sh`: old and new side by side on the same data.
6. The page for your yes, with the checksum of the file.

## Trial on g1-m14 and the way back
Plan, stop rules and times: `rollout-plan-sync-program.md` (ticket EVERY-WORKER-READY-AND-SELF-HEALING). How it stays on one machine: `one-machine-only.md`. g1-m14 could send before, so the way back is the same command with the old file, about 5 minutes. Before the start: its 159 files that lie only there are compared once more, and its folder `.cache/live-tree` is copied.

## What you would have to do
- say yes to the one command, and to pausing the healers for g1-m14 for two hours;
- sit at the screen of g1-m14 for the first hour: macOS may ask for a permission.

## Results

**Which program is "today's".** The workers run code `e13d499a`, program file `fb1d489b` (checked on 30 December in the records of m07, m10, m18 and m21). The hub itself runs the older `b39454b6`, which does not have the question to git's history at all. Every comparison must use `fb1d489b`; four runs of the evening used the hub's file by mistake and are thrown away.

**Compile.** First try 21:56 to 22:11: stopped on live, not on this program. A file of the value library had not arrived (`retirement.rs`, on live since about 22:21). No error in this program's own text up to there; most of it was not reached. Second try waits for the slot since 22:22.

**Today's program with a git that answers too slowly** (scratch folders on the hub's own disk, 600 new files, 60 s): none of the files was sent, a turn took 19 s in the middle (27 s at most), an edit of the machine reached the other one after 34 s, an edit from the other one arrived after 60 s or not at all. This is the fault of the real machines on a small scale. The same with 6,000 and 31,000 files, old and new side by side, follows after the build.

## Could the workers simply take the program the hub runs? (30 December, 22:41)

**My advice: no.** It sends quickly because it is older and does not check, not because it checks better.

| Same scratch data, both at the same time, a git that answers too slowly, 600 new files, 60 s | Hub's program (`b39454b6`, 20 December 14:21) | Workers' program (`fb1d489b`, 21 December 06:32) | New program |
|---|---|---|---|
| New files sent | 600, after 14 s | none | not built yet |
| Turn, middle / longest | 3.3 s / 8.5 s | 14.5 s / 19.1 s | |
| Edit to the other machine / from it | 16 s / 14 s | 15 s / 33 s | |
| A leftover from an old folder, never sent before | **is sent** | stays | must stay |
| A file the fleet had deleted, with a changed text | **is sent again** | **is sent again** | must stay |

- One run each; the two edit times rest on one edit per direction.
- The question to git's history came in with the source of 21 December, 00:17. It is there to keep old leftovers and deleted files from coming back. The hub's program knows neither the question nor its fault.
- On machines with thousands of old unsent files (g1-m01, m02, m05, m08 and others) that program would send them to everyone, old texts among them. That is the harm the holds are there to prevent.
- The rule that keeps a half-copied git pack in front is in the source since 20 December, 04:04, so the hub's program probably has that fault too; not tried. Whether it takes a long turn for a sleep is being tried.
- No approval record for `b39454b6` lies beside its file in the store (`fb1d489b` has one). Who put it on the hub is not known to me.
