# A new field in a load report and a scheduler with an older text

30 December 2026, 16:15. Read in the code, not tried, unless marked.

## Can the scheduler run an older text than live's?

1. **After every landing, for minutes.** It runs live's text directly and restarts by itself: files below `🌐️remote-execution` when they have been quiet for 2 minutes, at the latest after 9, never twice within 5. All other files it loads: after 30 minutes of quiet, at the latest after 2 hours. (Seen: 16:13 `current: false` since 15:51.)
2. **By the sealed fallback.** When live's text cannot be imported and the scheduler crashed several times at its start, it starts from the newest intact sealed snapshot, and goes back when live imports again.
3. **By a rollback of 1a** that leaves 1b on live.

## What one would see

- Workers: "the scheduler refused the report", a blocker of its own kind that names `need.withheld` (`🌡️load/📣️refusal`).
- Hub: a line about the sealed snapshot in `.cache/f/sidecars/build-scheduler.log`. The record `ready.json` names a fallback only for the agent, not for the scheduler.
- `repo fleet status`: machines that are busy, draining or short of disk grow old in their figures, the others not.

Rule for 1b: roll back 1b first, 1a after it.

## Take the known part of a report and count the unknown name?

**For:** a new field would cost one machine's detail for minutes and no longer its whole report, and the order of two landings would stop being a trap. The unknown name, counted and shown, says more than a missing machine does.

**Against:** a report whose field changed its meaning, or was misspelt, would be believed in part, and the closed schema is the place where such a mistake is stopped today. Two readings of one contract would exist, so every reader would have to be tested with both.

A way between (not built): only fields declared optional and informative may be dropped, by a name list in the schema; anything the placement decides by stays strict.
