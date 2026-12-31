# Standing lend: a marked worker is lent whenever its published condition allows it

Stage: `~/.local/share/semio/a-standing-lend-follows-the-machine-stage` (after `a-cancelled-job-ends-on-a-restarting-worker-stage`). Built, parses, pure parts run; no `bun test` yet.

## Today: what goes by itself, what needs a hand
- By itself: the mark, the lend ending after its `--for` (at most 10 min), the worker's own admission (refuses a lent unit that would delay a waiting local request).
- By a hand (a session): starting `stay-lent.sh` per machine; restarting it after its hours or after a hub restart. Poll up to 30 s, pause 180 s after each end, end only after 60 s of waiting plus record age.

## Design
- Policy row per machine: `drain lend <worker> --standing --disk-floor=<GiB> [--disk-begin --swap --round --backlog-begin --backlog --still]`; end with `--standing=off`.
  Kept in `build-scheduler.standing.json` beside the marks (drain command is the one writer). Needs no mark; without one `--reason` is required and the machine name must be a known one.
- **While a row stands, the machine counts as marked for everything but lent units**, with or without a drain mark, also after a mark ran out. Where no mark holds, every reader (placement, passes, demand, class openings, status) sees one made from the row: its reason, `setBy`, `setAtMs`, an end 1 to 2 days ahead that moves once a day (a stable text). A real mark that holds wins.
- Decisions: `build-scheduler.standing-state.json` (scheduler is the one writer): state, cause, since, noted sync start and sent log. Survives restarts, so `off` stays off.
- With a standing row the row alone decides: a timed `drain lend` of an older script has no effect on that machine.
- No mark is lifted. Lent means the same as before: compile units and plain actions; tests, type checks, checkout tests, remote operations and whole jobs still meet the mark or need a pass. Class marks and openings are untouched.
- States `lent`, `paused`, `off`; one `standing` event (EN / DE) per change of state, none when only the cause of a pause changes. `drain show` prints row, state, cause; the machine's `worker.why` in `repo fleet status` starts with the sentence.
- Pure decision `schedulerStandingDecisionV1`; holder `SchedulerStandingV1`; judged at every condition report and every 1 s sweep.

## What the scheduler receives
| Fact | Already there | Now from |
|---|---|---|
| Own waiters | no (`queued` also counts lent ones) | condition |
| Memory guard level | yes (`need.warden`) | condition (same source, changes sent at once) |
| Disk, swap, sync round, backlog, attest age, sent log, readiness, partition, sealing | no | condition |
| Sandbox confinement | yes (registration) | registration |

The `LoadReport` schema is `🏃️execution/🧬️schema/🌐️remote-execution.json`, which native code includes, so it is not touched. The worker posts a new closed document `Condition` to `POST /v1/fleet/condition` (worker role, own origin only). It reads its own replica's records; the hub reads no file of the store. Sent about every 6 s, and at once (sampled each 2 s) when "somebody waits", the guard level or readiness changes.

## Numbers
- Condition current: 15 s (two missed reports), by the hub's own clock at arrival.
- Calm time before lending again: **15 s**. A unit that starts is not taken back and holds memory for its whole run, while a pause costs nothing. An owner's run has short gaps between its steps (a grant ends, the next step asks); 15 s is meant to span them and keeps changes of state at most about 4 a minute. It is a choice, not measured; `calmSeconds` in the standing schema.
- Sync record 300 s, attestation 300 s, sealing behind 1800 s, confinement `full`: as the scripts have them.
- Per machine: disk to begin (floor+3) and to go on (floor), swap, round, backlog to begin (300) and to go on (1000), `still`.
- Stricter than the scripts: swap, round, partition and readiness pause on one reading (they needed two); 90 s of waiting is gone.
- Looser: a sync restart turns off only `still` machines (scripts: every machine stayed shut); memory `guard` or `danger` pauses and lending resumes by itself; no "disk 3 GiB above floor" once lent.

## Fail closed
No row, no condition, old condition, unknown shape or origin, unreadable record, no registered worker, confinement not `full`, stale guard state, a machine without disk/swap figures (non-macOS today): not lent. Row file damaged or gone after it was good: nothing is lent and the known machines stay shut, also after a restart (the state file keeps each row); `drain clear <worker>` or a new row writes the file anew from the known rows. Row and state file both lost before a restart: the rows are unknown and only drain marks shut. Damaged state file alone: the rows set before become `off`. A worker with older code sends nothing and is not lent.

## Times
"Last blocker ends" to "first unit may start", worker registered and polling:
up to 2 s sampling (owner, guard, ready) or up to 6 s report (disk, swap, round, backlog) + under 1 s send + 15 s calm + up to 1 s sweep, which also places. About **16 to 24 s**. After `--standing` is set: up to 3 s to read the row, then the same.
"Owner waits" to "nothing new starts": at once at the worker (its own admission refuses, `queue-order`); at the scheduler up to 1 s ledger view + up to 2 s sample + under 1 s send: **up to about 4 s**. Old: over 60 s.

## Units already running
They finish, as today. A published grant on g1-m17 showed a lent action 658 s old; g1-m18 did about 23 units a minute, so most are short, but there is no per-unit duration record here.
`🛰️agent/🎟️lease` holds one host grant per unit until the run ends; nothing in it gives memory back to a waiting local request. Possible later: when an own request waits longer than N s and would fit without the youngest lent grant, cancel that run and answer a retryable refusal, so the scheduler places it elsewhere. Not in this stage.

## Operating it
1. Apply the first stage, then this one. The hub's scheduler and the workers' agents restart.
2. Per machine, **first** end its `stay-lent.sh` and both watchers: a watcher's `drain set` takes the standing lend back.
3. Make sure a mark stands, then set the row. Floors of today's table: m10 26, m18 12, m07 18 (swap 3000), m16 15 (swap 6000), m14 26, m22 26 `--still`, m17 26 `--still`, m21 30 (swap 4000); m18 also `--round=200 --swap=6000`.
- `drain set <worker>` and `drain clear` take the standing lend back and say so: a freshly set mark means shut. No renewal of a mark is needed while a row stands. `drain clear <worker>` opens the machine for everything.

## What remains
- **Priority proof** (not in the product; the coordinator proves before setting a row, and takes rows back when the priority module or its use in the worker changes). Into the product: the worker publishes the sum of the lowering way it runs and the sum of its last green proof in `Condition`; the decision pauses with cause `unproven` unless they are equal; the proof becomes a `repo` verb run through a pass.
- `repo remote-execution drain` (stage `remote-execution-drain-command-stage`) hands words through as typed, so `--standing` reaches the command. To follow there: its `help` should print the standing syntax (`texts.syntax` of the standing schema), mention the standing lend beside "the way with an end", and add one `lend … --standing` row to its case table. No base collides.
- Lending resumes only for machines whose agent is the sidecar agent; a hand-started `remote-execution worker` publishes nothing.
- The agent reads the ledger view every 2 s (before: with the 5 s report). It takes no lock and reclaims nothing, but reads every grant and waiter file, checks their processes, may run `ps -A` (kept 5 s) and takes a host sample when the shared one is older than 15 s, all on the agent's event loop. Not measured on a loaded Mac.
- `waiting` also counts our own services and readiness stages that queue at the gate (`interactive-service`, `command` labelled `stage:…`); while one waits, its machine is not lent.
- A timed `drain lend` on a machine shut by its row alone answers "not drained"; it would have no effect there anyway.
- During a scheduler hand-over, conditions can reach either process; the older one may say `no-record` once. A written `off` is kept.
