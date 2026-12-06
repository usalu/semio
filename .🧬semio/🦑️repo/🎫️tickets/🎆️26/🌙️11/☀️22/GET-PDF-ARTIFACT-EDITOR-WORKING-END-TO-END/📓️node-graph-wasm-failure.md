# node-graph wasm:prototype failure

## Finding

- `repo run @semio-tech/framework-os-node-graph-rs:wasm:prototype --verbose` run alone on the live tree: compiled `semio-os-node-graph` and `semio-os-node-graph-component` for wasm, exit 0 (3 runs of graph planning stalls on the loaded host, about 45 min wall time, nothing wrong in the code). Only warnings (unused `Serialize` import in the NodeGraph `🦀️.rs`, unused `admit_retained_clone_*` imports in value projection field).
- No compile error from the value or retirement refactor, and no missing derive-root dependency reproduces now (`📓️derive-root-missing-value-dep.md` is resolved for this crate).
- In the original plugin build log (`🗑️generated/a-pDN4if/build-browser-plugin.log`) the same task was re-executed later in the same invocation and reported `Successfully ran target wasm` (1m 19s). The first failure printed no own output at all (empty reason in the Nx footer), after a roughly 1 h capacity and source-admission stall. It was a transient failure, not a code defect: most likely the task ended while its build-implementation sources moved under it (concurrent edits by peer agents), which the repo reports as a rerun-worthy condition.

## Reporting defect (fixed)

`settleNxRunReportedV1` printed only the footer (`Failed tasks`, empty reason) and never the failed task's own output, although `nxFailedTaskTailsV1` already existed and was used only by the remote-execution sidecar. Nx hides output of successful tasks and, with the repo's quiet progress, the failure body was lost in the 18 MB stage log.

Fix in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🧶️nx/🪵️failure-tail/🟦️.ts`: after the summary lines the report now writes, per failed task, a bilingual header and the last lines of that task's own output (or the declared "printed no output at all" line). Failure output is therefore always shown.

Test: `…/🪵️failure-tail/🧪️tests/🧾️summary/🟦️.ts` asserts the task's error line and the new header (7 pass, `bun test`). A stale expectation of the same test (unreported tail for a run without footer was expected empty, but the unreported-tail feature prints it) was corrected.

## Open

- The first-run silent failure's exact signal/exit status is only in the stage log of the original run; with the fix a recurrence will print the task output or the "no output" line.
- Running `repo cargo` needs `--` before the Cargo subcommand (`repo cargo -- check ...`).
