# 🩹️ Verification Fixes

Apply from the repo root: `patch -p0 < FILE`. All five pass `patch -p0 --dry-run`. Not applied (live tree frozen for the component rebuilds). Not yet re-run.

| Patch | Failure it fixes | Root cause |
|---|---|---|
| `1-churn-test-import-depth.patch` | churn-exit-75, `owner-isolation/🧪️tests/🟦️.ts`: `Cannot find module '../../../../../../../../🔨️modules/📁️filesystem/…/🔁️churn/🟦️.ts'` | The test sits one directory deeper than `owner-isolation/🟦️.ts`, which uses 8 `..`; the test needs 9. |
| `2-nx-status-lines-test.patch` | kill-records, nx test "the status line names status, signal, failed tasks and sender": expected `SIGINT ended the run or one of its tasks` | `fixture.runs[0]` is a skipped-dependents footer, which the existing code (`nxStatusFromSkippedDependentsV1`) answers with the `skippedDependents` text. The test now uses `runSignals[0]` (a task that died of SIGTERM under Nx exit 130), which is the case the patch changed and asserts the `unsignalled` text for SIGTERM. |
| `3-nx-real-failure-fixture-line.patch` | kill-records, fixture row `real-failure-with-130-is-not-rerun` expected the `unsignalled` text | Same footer, same `skippedDependents` text; the row now expects its own wording. |
| `4-raw-senders-git-free.patch` (replaces the earlier timeout patch) | kill-records, `🔭️raw-senders`: failed in the snapshot, timed out live | The test listed files with `git ls-files` and `git grep`, so a snapshot without a worktree saw no file and failed "remove migrated files from files.txt". It now enumerates with the repo's own `asynchronousLimitsInventoryV1` (`🚧️limits/📁️inventory`, roots `limitsAllRootsV1` plus `🎓️teaching` and `🧪️tests`, the roots `files.txt` already covers) and checks it against an independent `readdirSync` walk. No git. The walk of about 80000 entries takes about 10 s, so the default 5 s still cannot hold; the test keeps an explicit 180 s timeout (measured 10 to 20 s). |
| `5-prerequisites-kill-record.patch` | Raw sender found by fix 4 in `🔬️test-file/🧱️prerequisites/🟦️.ts` | The abort handler of `runTestFilePrerequisiteV1` sent `child.kill("SIGTERM")` unrecorded. It now calls `terminateOwnedChildTreeGracefullyV1(child,{record:ownedKillRecorderV1("repo run <task>",()=>"cancellation: prerequisite <task> ended by the abort signal of the test file run")})`: the signal goes to the whole `repo run` tree (SIGKILL after the grace), and every signal writes a kill record (kind `cancellation`) that the death note of the victim reads. The file is not listed in `files.txt`, and the patched file contains no raw signal call. Re-read and dry-run clean against the live file; its tests do not exercise the abort path. |
| (no patch; already applied live by someone else) | gis-open-grants wire unit test did not compile: `E0425 cannot find function retire_step in module super::super` at `📥️input/📡️wire/🪪️lifecycle-ack.rs:225` | The unchanged file called `super::super::retire_step`, which it never defined. The live file now calls `semio_plugin_abi::actor_input_receipt::retire_step` (same signature), which is exactly the fix I was about to stage. The wire test needs a rerun. |

## Found by fix 4

The git-free scan sees an untracked file the old scan could not: `🏗️build/🔬️test-file/🧱️prerequisites/🟦️.ts` contains a raw kill and is not in `files.txt` (untracked, a peer's new file). The test fails on it until that file is moved behind the recorder or listed. Run in a scratch copy with it listed, the test passes (3 expects).

## Oracles

Run: kill-records `🧫️kill-record/🐍️.py` output equals `expected.jsonl` byte for byte; the nx `🛰️interruption/🐍️.py` runs and prints its readings; churn `🐍️oracle/🐍️.py` equals every `retry` and `churnCases` expectation of the fixture.
