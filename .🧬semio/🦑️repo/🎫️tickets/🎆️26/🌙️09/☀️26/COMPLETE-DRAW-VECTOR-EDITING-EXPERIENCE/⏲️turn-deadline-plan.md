# ⏲️ Real turn deadlines: the first update after the release

Decided by the coordinator on 2026-12-24: **not in the third build.** It interrupts code that has never been interrupted, counts turns in several ceilings, and does not change the stored form.

## Why

The browser bridge narrows only `slice.fuel` (`🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts:324-325`), so every guest turn runs under its Source's lifetime deadline of one year (`🔣️stock.json`). `scaled_step_budget_us` then gives each nested slice 1/16 of that year: the 2 ms cleanup slice and the 8 ms operation slice never end a turn, and long work blocks input. The year is right for the Source, which outlives succession; it is wrong for a turn.

## Already written, not compiled, not run

- `🧾️edits/turn-deadline.json`: the poll crossing's `slice.deadlineUs` becomes the granted `wallMs`, at most 16 ms for a turn with a command page or `ui-intent`. The Source deadline is untouched. Law for the derivation with an SQLite oracle.
- `🧾️edits/cleanup-slice.json`: a passed deadline pauses the live cleanup pump instead of closing it (`🔁️cleanup-turns/🦀️.rs:152`, which would fault the instance with `AlreadyClosing`). Its law sweeps the deadline by microseconds, so it may not fail reliably without the fix.

The two name each other in `with`; `check-all-plans.py` refuses one without the other. Both are out of its `SOURCES` until this plan starts.

## To do before the two go in

1. **Encoding** pauses instead of refusing: `🧰️framework/🔨️modules/🧵️job/⏱️context/🛫️encoding/🦀️.rs:170,229,253` (`WorkLimit`).
2. **Member open** pauses instead of refusing: `…/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs:297,414` (`Capacity`).
3. **Ceilings count turns without progress, not turns.** A turn that yields before it can do anything is not idle evidence. Check and change: `TYPED_OPERATION_STALL_FAULT_CEILING` (`👷️job/🦀️.rs:302`), `COLD_PAIR_LOAD_IDLE_POLL_CEILING` (`📥️cold-pair/🦀️.rs:155`), `COMMAND_IDLE_TURN_LIMIT` (`⏱️command-stall/🦀️.rs:7`), `RUNTIME_CLOSE_ZERO_PROGRESS_LIMIT` (`🚪️opening/🦀️.rs:173`), `RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT` (`🧹️cleanup-vocabulary/🦀️.rs:236`), `TURN_IDLE_LIMIT` (`🚧️turn-verdict`). Which of them count a yielded turn today is not checked.
4. **Every yield is woken.** For each newly yielding place (typed-operation slice, cleanup pump, job and worker step budgets, document load, patch close), the turn must still report runnable work. Not checked.
5. **The end-to-end law**, through `native_host_turn` with a test clock: long work is cut into turns; input gets its turn within the deadline; nothing is lost or repeated; no fault; the actor ends idle.
6. **A growth bound** for retirement that is paused while input keeps arriving, with a law.

The other sites found (replay log, progress-overlay store, wgpu ingress, instance close) are in the table in `⏱️speed.md`; none is on the React page's path as far as read. All of it was found by text search.

## Measure

On one page, both lists together, against the build without them: 30 of 30 gestures land, the longest guest turn, the time from input to the composite patch. Watch whether the admission that never starts changes: a real deadline is a different path through `should_yield`.
