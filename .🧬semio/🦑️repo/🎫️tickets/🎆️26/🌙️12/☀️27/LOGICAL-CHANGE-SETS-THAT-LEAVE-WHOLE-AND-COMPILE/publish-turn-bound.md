# 🚿️ A publish turn that ends

29 December, ~04:00. Read in `next-binary-seal-stage`, nothing run. Line numbers are of the stage's publish part (`🔄️engine-refresh/📮️publish/🦀️.rs`) and daemon (`🏃️daemon/🦀️.rs`).

## 1. What is measured, and what counts as progress
- Daemon watchdog: `since_ms` of the phase, `stallMilliseconds` 1,200 s; reset by every `phase.mark`. `publish_pass` marks `publish-file` before every file, so storing texts one by one does reset it. Silent parts: one very large file, `judge_round` (reads journals), a slow history question (10 s bound).
- Healer `restart-wedged` (`🧷️sidecars/🚑️healer/🦀️.rs:69`): health record 600 s old and no beat younger than 600 s. The health record is written once per loop turn (daemon ~643), so a long turn ages it. Healer `restart-replica`: attestation 1,200 s old, unless the activity record shows progress; the stage counts sent files as progress.
- The candidate today: `publish_between` runs ALL slices of a batch inside one loop turn (touched window 256 paths, walk chunk 2,000). At seconds per file that is far over 10 minutes. So the fault would happen again.

## 2. Ending after a slice
- Entries already reach the journal while the pass runs: `commit_published` every `appendBatchFiles` 64 or `appendBatchMilliseconds` 2,000 (`:1053`). The text-before-entry gap is at most that batch.
- `pack_budget_left` bounds bytes of pack checking, `check_progress` reports it, `paused` is the delete breaker. None bounds the turn.
- `publish_between` already ends early when its `between` says `false`: the paths not looked at go to `retry`, the daemon puts them back into `touched`, and the window rotates.

## 3. Lost or doubled
- Sent files have entries and register rows; unsent ones are retried. Nothing is doubled: an unchanged row is skipped.
- Change sets: the open-set record names the waiting paths and is completed by a later round; receivers wait for the completion, so a set arrives whole. It is not split.
- Deletions run only in the slice that ends a batch: under a backlog they wait until the remaining batch fits into one turn.
- The ring and the history answers are kept in the replica. A stored text without entry is no publication (repair C).

## 4. Smallest repair (about 30 lines plus test)
- `🏃️daemon`: pace `publishTurnMilliseconds` (60,000) in the schema; `read_between` gets the turn's start and returns `false` once the budget is spent (the three call sites pass `turn_started`). Each call still sends at least one slice, so there is always progress.
- `📮️publish`: `self.at("judge-round")` in `judge_round`.
- Hot list: put its `retry` back into `touched` (today it is dropped).
- Tests: daemon unit test of the budget; engine test that repeated one-slice rounds send 300 files and a deletion among them.
- Longest turn then: 60 s budget, plus one slice (2 s and the file in hand) per publish call (three calls), plus `judge_round` of 2,000 paths and the other duties. A single file larger than the rest of the budget goes out whole. A change set does not make the turn longer, it only stays open across turns.
- Tests to run again: daemon tests, engine scenarios of `publish_between` and of change sets.

## 5. As built (29 December, ~05:00, not compiled yet)
- Instead of dropping the rest of a batch into `retry`, the daemon keeps the judged batch (`Round`) and goes on with it in the next turn (`publish_within`, pace `publishTurnMilliseconds` 60,000). Judgement, sets and deletions are those of one batch; new files wait in `touched` for the next batch, so deletions cannot be starved.
- The walk keeps its own round and moves its cursor only when the round is done; the hot list puts its `retry` back.
- Not covered by a test: the daemon's wiring itself (the engine test drives `publish_within` with 2,000 files and a kill).
