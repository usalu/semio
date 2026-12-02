# Warden victim policy at danger and death-note attribution

## Evidence
`alarms.jsonl`: at `danger` (compressed, critical pressure) the warden cancelled `bun-eval` pid 30850 at 2494 MB inside its grant of 4446 MB. Old order (`dearer`): last-resort, then sheltered (in grant) after unsheltered, then largest megabytes. Ungranted trees that are not warden subjects are never candidates, and over-grant subjects were ordered only by size, so a bigger in-grant tree was taken as soon as the deficit exceeded what the smaller ones freed. Cancel was the only danger action.

## Policy (decideHostWardenV1, `🛡️warden/🟦️.ts`)
Victim order at danger, first goes first: last-resort stage last; `tier` 0 ungranted/unadmitted, 1 over grant (largest overshoot first), 2 within grant; then footprint, suspended before running, cheapest to lose.
In-grant (tier 2) victims: a running one that can pause is SUSPENDED (SIGSTOP, resumable) instead of cancelled, counted as freeing nothing (so the loop keeps going to cheaper victims and never counts a pause as relief). A suspended in-grant tree is cancelled at danger only after `pauseDeadlineSeconds` suspended and only while the deficit is still open (last resort); the overdue/limit paths are unchanged. Protection is not loosened: nothing is exempt, the order and the pause grace changed.
Mirrored in the independent Python oracle (`🧪️tests/🐍️.py`), fixture regenerated with `--write` (2 rows cancel -> suspend).

## Death note (`🎛️owned-execution/🪦️death-note`)
`wardenKillSenderV1(pid,file,now)` reads `<host-capacity>/warden/alarms.jsonl` newest-first within `wardenAlarmWindowMilliseconds` (120 s, schema) for a cancel/suspend alarm of exactly that pid; `ownedDeathNoteV1` then uses `diedWarden` (en+de): warden, action, alarm id `<subject id>@<atMs>`, reason, trigger and the alarm's own text. `runOwnedCommand` passes it. Without an alarm the unattributed text is unchanged.

## Tests
- `🛟️grant-shelter/🟦️.test.ts`: in-grant 2494/4446 spared vs over-grant and ungranted (3 tests added); overshoot order; suspend before cancel and the pause deadline.
- `🪦️death-note/🧪️tests/🟦️.ts`: warden attribution en+de, report/other pid/old alarm/missing file unattributed.
- `🧪️tests/🟦️.ts` updated: danger now suspends in-grant trees (assertions "danger never suspends" replaced), ceiling test expects suspend for the in-grant hub unit.
Results (`repo test-file`): warden tests/🟦️.ts exit 0 (79 pass), grant-shelter exit 0 (6 pass), swap-churn 0, containment 0, out-of-memory-replay 0, healthy-paging 0, death-note 0 (10 pass).
