# 🧺️ One carried job builds and describes many components (31 December 2026)

Stage `~/.local/share/semio/one-carried-job-describes-many-components-stage`, 13 files. Not landed. The sum stands at the end. Written by `stage-joint-build.py` (with `stage-joint-build-tests.py`); counter-test `…-red-CHECK-ONLY-stage`, by `stage-joint-build-red.py`.

**It contains the whole of `a-carried-build-describes-its-component-stage`** (remote-exec, 10 files) on the same bases. Decided by the coordinating session: this one lands, that one falls away; remote-exec reads it once before.

## Why

The hub's 45 components share almost all crates. In one Cargo call each crate compiles once (4,001 instead of 41,159 of our own), with or without a unit cache. Conditions of the coordinating session: a broken job loses only what was in work (here); the job says how many crates it built (`a-carried-job-says-what-the-cache-did-stage` of remote-exec, from the unit cache's own rows).

## What it changes on top

| Where | Change |
|---|---|
| `🧳️carried-source/🟦️.ts` | `--keep-going` for `build` as for `check`: one component that fails does not stop the others |
| `👷️worker/🟦️.ts` | the descriptors of finished components come back from a failed job too (the requester already fetched them, `🔌️client/🟦️.ts:306`); the job still fails with its exit code. A plain build is as before: files only from a green job |
| `🧰️artifact-tool/` | several packages: one build, one build of the tool, then the tool for each component; files below `<package>/`; the report names every component with its digest or its failed step, and `seconds`: how long after the start of the build its `.wasm` was linked |
| refusal before sending | one to 31 different packages (64 files in one answer: the log and two per component) |

A job that ended with 0 must bring the files of every named package: one missing or wrong folder turns it red, and the others still come back (asked by remote-exec, with a test for three kinds of fault).

The report is written again after every component, by a rename.

## Limits

- 31 components per job, so the hub's 45 need at least two jobs, and the second compiles the common crates again as long as no cache works. The package list is one argument of at most 1,024 characters; of the hub's names any 33 fit, so 31 is the tighter limit.
- Finished files travel at the END of a job, and only when its own process ended by itself, green or red. **A job that is cancelled, hits its time limit or loses its machine returns nothing** (`🌐️remote-execution/👷️worker/🟦️.ts:572`, 583, 584; found by remote-exec, I had written it wrongly). So: small groups with ample time.
- Cargo may link the components late. Groups of at most 20 minutes for the beginning (coordinating session); `seconds` of the first group tells whether Cargo links late.
- With `--artifact-tool` the `.wasm` itself does not come back (as in the first stage).
- A plain build of 64 packages would need 65 files and fail at the return; at most 63.
- Beside `a-carried-job-takes-its-lane-with-it`: the runner copies every `.wasm` out of the lane before the job's processes end, so that stage cannot take it away. It sees two new lanes and removes neither. Cure by lean-builds: `a-carried-job-takes-all-its-lanes-with-it-stage` (e8b8ca71…, 7 files, right behind it; not proven yet). Until both are live: write down machine and both lane ids of every joint job (`carried-logs-compared.py` prints them), tell lean-builds, delete nothing by hand.

## Checked and not checked

- Checked: every file parses; both Python models write and confirm their vectors (24 jobs, 13 refusals).
- Not run: the TypeScript tests (queued in the light line, paused now), the counter-test, types, a real job.

## Roll back

Restore the bases of `stage.json`; the folder `🧰️artifact-tool` is new and goes. No data format on disk changes. Requester and worker must both have it: an older worker refuses the argument.

## First group (after the cache cure is live and proven)

`semio-hub-stdio-media-component` with the components `stdio` and `stdio-binary`: 632 own crates together, 1,753 one by one; the smallest union of all pairs. None of the three contains the crates still open on live (sequence, drawing, puzzle 5d, mesh export). To watch: seconds, peak memory while linking, `seconds` of the first `.wasm`, free disk.

## Sum and state (15:36)

`stage-sum.py`: 274b3d5916a9a70e3553f039b1d28201d7a08f47ffa7b564d31842c68238e346 (13 files).

- 9ff1092a: tests official yes, 44 of 44 (15:26, fast-landings), would-promote promotable (15:34), types 3 new errors in one line (parameter properties of `StepFailureV1`).
- 274b3d59: that class with plain fields, nothing else. fast-landings repeats types, tests and would-promote. The two counter-tests have no result yet.
- The test for missing files was announced with a494fae8 and 7c9b3065 but was NOT in them: the generator cut it out again, found by remote-exec. It is in since 9ff1092a.
- Landing in two steps, laid by fast-landings: first the tool with schema and tests, then policy, worker and carried source.
