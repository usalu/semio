# New sync program: what you decide, state 30 December 2026

**No yes is asked for yet.** The text of the program is finished, but it has not been compiled in this form. This page replaces the state table of `native-candidate-for-the-user.md`; that page keeps the background.

## The question, once it is ready
May g1-m14 run the new sync program for some hours, installed by hand with one command? All holds stay, nothing is published, and no source file of it goes live before every machine runs it.

## The strongest reason, measured on 30 December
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
Not there yet.
