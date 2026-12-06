# node-graph wasm:prototype "stopped" in the plugin run

## Target definition (not the cause)

`@semio-tech/framework-os-node-graph-rs:wasm` (`🕸️NodeGraph/📦️packages/🦀️rust/📋️project.json`) is a discrete, cached `repo:script` target (`cache: true`, one output `.🧾️store/wasm.json`, no `continuous`, no `dependsOn`, no timeout). The Nx runner has `nxBail` false by default and the repo passes no `--nx-bail`. The build budget `BUILD_BUDGET_MS` is 0 (unlimited). Nothing in the definition lets Nx or the repo stop the task.

## Finding 1: exit status 130 is Nx 23.2's accounting, not a signal or a stopped task

`node_modules/nx/dist/src/tasks-runner/run-command.js`: `exitCode = !completed ? 130 : ...`, `completed = didCommandComplete(tasks, taskResults)`. A discrete task without an entry in `taskResults` makes the run "not completed". Dependents skipped after a failed dependency are completed with status `skipped`, and `task-orchestrator.js#completeTasks` reports only non-skipped tasks to the lifecycle that builds `taskResults`. So every failed task that has a dependent (here `framework-os-dev:plugin:prototype`, listed under "Tasks not run") ends the run with 130, whatever the failing task's own status was. The footer has no "Tasks stopped" list: no task was stopped, no signal was involved. This explains why four builds ended 130, why no sender exists, and why `wasm:prototype` alone passes (no dependent, or success).

## Finding 2: the real failure, as far as the logs show

In `🗑️generated/a-IxqCGf/build-browser-plugin.log` the heartbeats `[native:owner-command] still running` (to 150 s) and `[os/node-graph] still running` (to 100 s) and the cargo output keep coming after Nx printed its footer and performance report (heartbeats 10 s to 40 s before it, 50 s and more after it). Nx declared the task failed about 90 s into its native cargo command, while the wrapper and cargo kept running (orphaned from Nx's view, printing into the same stream, which also splices the Nx footer into a cargo warning mid-line). The task failed from Nx's side without an error line of its own: the executor (`⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟨️.mjs`, `executeOwnerArgumentsV1` -> `delegate` -> `finishNxTaskV1`) returned or threw while its child was alive. The exit status of that task is not in any log. No cargo error exists in the output, so the code did not fail to compile.

Not proven: which statement of the executor ended early (candidates: the delegate run-commands process group, `settleStoreReceiptV1`/`finishNxTaskV1`, the loaded-source identity check `nxTaskArgumentsSourceIdentityV1` throwing when peers edit the executor's closure while the task runs). This is the next thing to instrument: write the task's exit code and the thrown error of `executeOwnerArgumentsV1` to stderr (it currently swallows the settle failure with `.catch(()=>undefined)` and rethrows the delegate error only to Nx, whose failed-task output the repo's streaming hides).

## Fix at the source of the misreading

`🔧️tools/🧶️nx/🪵️failure-tail/🟦️.ts` and schema: `nxStatusFromSkippedDependentsV1(tail)` recognises a footer with failed tasks, not-run dependents and no stopped list. `nxUnsignalledStatusLinesV1` then says (en/de, `skippedDependents`) that 130 only reflects the skipped dependents and that the failure itself stands, instead of "no signal reached this run ... a task was stopped". The `interruptedRerun` text no longer claims an outside interruption; it says the failed tasks printed nothing of their own and the run starts again once (the rerun policy is unchanged). Test fixture `🧪️tests/🛰️interruption/🔣️.json` updated; `bun test` there: 5 pass; `🧾️summary`: 7 pass. `🧪️tests/🟦️.ts` still has 3 failures about the edit-restart wording (`nx-edit-restart-en`), which predate this change.

The earlier note `📓️plugin-build-sigint.md` ("sender not recoverable ... foreign signal") is superseded: there was no signal.
