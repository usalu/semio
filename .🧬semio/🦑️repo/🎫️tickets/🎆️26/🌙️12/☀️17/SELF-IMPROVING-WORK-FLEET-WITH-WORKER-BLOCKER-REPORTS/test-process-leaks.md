# Test process leaks (blocker g1-server-902)

## Cause
- The runner side (`🪦️orphans`, used by `bunTestCeilingV1`) found a file's leftovers only by what a 500 ms tick had seen (parent chain or process group of the `bun test` pid). A helper that was spawned detached and whose parent ended between two ticks (launcher hand-over, a ready sidecar of a scratch copy) was reparented to pid 1, left the group and was never seen: it lived on (`role.ts cache`, 20 h).
- `runBudgetedTestCommand` spawned `bun test` detached but never registered it with the reaper sentinel, so SIGKILL of the harness orphaned the whole test tree on every platform (the child-side preload only covers `bun test` itself).
- The orphan report was a stderr line only; the run still passed.
- The `launcher-handover` test killed launcher pids with SIGKILL (role children orphaned) and only knew the pids it had parsed before an assertion failed.
- Orphaned `rustc` with a dead cargo: not provably a test leak, left alone (not killed).

## Fix
- Run token: every `bun test` run gets `SEMIO_TEST_RUN_TOKEN=<runner pid>-<uuid>` in its environment (schema `🧬️schema/🔣️.json`, `Protocol.tokenVariable`). At the end of the run the runner finds every process still carrying it, wherever it is in the tree (macOS `ps -E`, Linux `/proc/<pid>/environ`), stops its tree, names it in EN/DE and the run FAILS (`runBudgetedTestCommand` reason `survivors`, `runOwnedCommand` throws). Only processes with the run's own token are touched.
- Harness death: `runBudgetedTestCommand` now registers the test process with the reaper sentinel (`reapWithParentV1`): darwin/linux sentinel stops the tree when the parent pipe closes, Windows job object with KILL_ON_JOB_CLOSE (existing reaper); `bun test` itself keeps the parent-death worker preload. No new native code.
- `reapTestChildrenV1(pids, within)`: tests end their own helpers (tree first, only when the whole command line names the test scratch folder) and get the survivors back.
- `launcher-handover` test: reaps by tree, also from the log pids, and asserts no survivor.
- The ready-fallback sidecar leak is covered by the token sweep without touching the readiness-fallback test (other agent).

## Progress test
`💾️storage/🧪️tests/📶️progress/🟦️.ts` no longer searches the source text. It stages a real group, replays it through the real `verifyJavascriptDependencyDescriptorGroupV1` (extracted function, pacing forced to 0) and asserts the published `store-input-replay` counters (several, never going back, moving) and that the real stall tracker takes every distinct line as progress. The publish-binding loop lives inside the private monolithic producer and is covered by the stall-tracker law only.

## Verification
- orphans tests: 15 pass (new: token sweep with fake host, real tagged helper found/stopped, `reapTestChildrenV1`).
- launcher-handover: 2 pass, no process left.
- progress: 2 pass.
- ceiling tests: pass. `testing/🎛️execution` suite: 1 failure unrelated to this change (bundle includes `🔒️leases/♻️retirement` via `🔒️leases/🟦️.ts`, other agent's edit).
