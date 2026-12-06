# Plugin build ends with exit status 130 (SIGINT) in node-graph wasm:prototype

## What the evidence says

- Run `🗑️generated/a-ULKSUD`: Nx footer lists `@semio-tech/framework-os-node-graph-rs:wasm:prototype` as failed and `framework-os-dev:plugin:prototype` as not run; the wrapper reports `failed with exit status 130`. The stdout log of the task ends in the middle of a cargo warning flood (no `error:` line, no phase ledger of the task): the task was cut while compiling, after 7m36s of a 16m7s Nx run.
- The earlier run `a-pDN4if` failed in the same task with exit status 1 and parsed fine.
- Host warden (`~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`, `warden.log`, `cancelled/`): between 10:27 and 11:17 it only suspended and resumed (SIGSTOP/SIGCONT): pid 59331 (door) 10:47 to 10:49, pid 86380 (remote cache bun, 844 MB over a 218 MB grant) 10:54 to 10:56, `bun-eval` pid 2533 10:47 and 10:59. No `cancel`, `cancelled/` is empty, `capacity status` shows `cancelled 0`. The warden did not send SIGINT or SIGTERM to the build, and it never sends SIGINT at all.
- The scheduler (`repo scheduler status`) has no `cancelled`, `runner-lost` or `expired` job for the plugin key; its jobs ended `failed: repository:command failed (1)`.
- The repo wrapper (`🚀️bootstrap/📜️script.ts`) sets `cancelled` only from a signal it received or its own budget; its log has no `[nx] SIGINT reached this run` line. So no signal reached the repo process that started Nx.
- The acceptance harness forwards SIGINT/SIGTERM only when it itself receives one.

## Why 130 is not proof of a SIGINT

Nx 23.2 (`node_modules/nx/dist/src/tasks-runner/run-command.js`): `exitCode = !completed ? signalToCode('SIGINT') : ...`. `completed` is false when a discrete task has no result or any task is `stopped`; a signal that Nx itself receives (SIGINT, SIGTERM, SIGHUP in `task-orchestrator.js#setupSignalHandlers`) stops its tasks and ends in the same status. So 130 means "Nx considers the run interrupted", with or without a signal, and the sender is not part of it.

## Sender

Not recoverable for the three runs: no component of this repo records the sender of a foreign signal (the warden records only its own cancels, the kill ledger only owned executions), and the logs of the dead processes carry none. Candidates ruled out: warden (no cancel), capacity grant (no preempt line, the pool did not cancel), repo scheduler (no cancelled job), Nx wrapper budget (no `[budget]` line), graph generation supersession (no source-authority line, the run executed tasks). What remains is a signal to the Nx process group from outside the repo tree (a peer agent's cleanup of "its" Nx processes, the session or terminal that owns the shell, or a harness timeout); the shared host runs several agents.

## Fix (source of the symptom, not a cover-up)

Changed `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🧶️nx/🪵️failure-tail/🟦️.ts` and its schema:

- Footer retention: `createNxFailureTailV1` keeps the `Failed tasks`, `Tasks not run` and `Tasks stopped` lists (bounded by `maximumFooterLines`, decided when each complete line arrives, colour codes removed) and `text()` puts them in front when the 256 KiB tail has lost them. The footer of a run that keeps printing after it (the run above printed megabytes of cargo output after Nx wrote it) can no longer disappear, which is what produced "no failed task is named".
- `nxExitSignalV1`, `nxUnsignalledStatusLinesV1`: a status of 129/130/143 without a signal at the wrapper is reported in English and German with the status, its signal, the failed tasks and the sender (`sender` input; unknown says so).
- `nxInterruptedFromOutsideV1` and `settleNxRunReportedV1`: a run that ended with a signal status and whose failed tasks printed nothing of their own runs again once (`maximumInterruptionReruns`, schema), the tasks that finished come from the Nx cache; a failure with its own output and 130 is not rerun. The reruns are counted in the summary.
- `📜️script.ts`: `nxSenderOfInterruptionV1` reads the warden cancel records below the wrapper's pid since the attempt started and hands them to the report as the sender; a foreign `kill` leaves none and is reported as unknown.

## Tests

`🪵️failure-tail/🧪️tests/🛰️interruption/` (`🔣️.json` language-agnostic cases, `🐍️.py` independent oracle, `🟦️.ts` with bun): 5 pass. The summary test (7) passes. `🧪️tests/🟦️.ts` has 3 failures in churn wording tests (`Taking a new snapshot`, `kept changing in all`, `retries-exhausted`) that come from the churn module's changed texts, not from this change.

Not run: the full 60 to 90 min plugin build; the rerun path was exercised with injected runs only.

## Churn wording tests

Cause: the churn texts changed on purpose. The canonical en and de wording lives in `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🔣️.json` (`texts.en.retry`, `texts.en.exhausted`, and the de counterparts). The new retry line says "Retrying the snapshot, attempt N of M"; the exhausted line says "reported a change in M attempts (reason). Run the command again with fresh inputs." The test expectations and the nx fixture still had the old wording, so nothing regressed in the implementation.

Changed, `🪵️failure-tail/🧪️tests/`:

- `🟦️.ts`: the retry announcement expects `Retrying the snapshot, attempt 2 of 4` (en) and `Neuer Schnappschuss, Versuch 2 von 4` (de); the exhausted check expects `reported a change in <maximum> attempts`.
- `🔣️.json`: `nx-exhausted-en` and `nx-exhausted-de` texts use the canonical wording, so the refusal table classifies them as `retries-exhausted`.

Result: `bun test` on `🪵️failure-tail/🧪️tests/🟦️.ts` is green (11 pass, 0 fail). The independent python oracle already derives its patterns from the schema, so it needed no change.

Not in scope, same stale wording: `🧾️observation/🔁️churn/🧪️tests/🧾️refusals/🔣️.json` (`exhausted-en`, `exhausted-de`). Its test file has 5 failures until those two fixtures are updated to the canonical texts.

Updated `churn/🧪️tests/🧾️refusals/🔣️.json` `exhausted-en`/`exhausted-de` to the canonical wording. Its test file now has 4 pass, 3 fail; the failures are the message-site scans (`compiler-source-custody`, `Admitted source digests disagree`), not the exhausted texts, and are not yet investigated.

## Churn refusal message-site scans (green)

Cause: the declared class table `🔁️churn/🧬️schema/🧾️refusals.json` lagged sources that moved or were reworded; no site emitted an undeclared hard-coded message the scan was wrong about, so the scan stayed unchanged. Fixes:

- `compiler-source-custody`: `Live compiler source differs from retained snapshot` now declared (no trailing colon) at `native-build/🟦️.ts` and `native-build/📥️source/👁️drift/🟦️.ts`; marker `liveCargoOriginDriftV1(` added to the class.
- `admitted-cargo-plan`: `Admitted source digests disagree` also declared at `native-build/🟦️.ts`.
- `unadmitted-source`: `Scoped checkout generation changed before custody` declared at `checkout-snapshot/🟦️.ts`; `current-physical-source`: `Required component ` at `host-stale/🟦️.ts`.
- `cargo-preparation-custody`: `Observed Cargo path disappeared during preparation`, `Held Cargo preparation input differs from captured cut`, `Held Cargo workspace discovery differs from captured cut` declared at their sites.
- `escaped-concurrent-edit`: en text is now the canonical `then restarting with a fresh snapshot` (format-stamps schema `editfailure`); the table and `🧪️tests/🧾️refusals/🔣️.json` `edit-restart-en` follow it.
- Source: `cargo/🛠️preparation/🧾️custody/📸️cut/🟦️.ts` no longer hides the message in a `detail` constant; the literal sits in the `concurrentEditV1(` and `staleImplementationV1(` calls so the throw-site scan sees the typed constructor.

Result: `bun test` on `🧪️tests/🧾️refusals/🟦️.ts` 7 pass, 0 fail. Not fixed: the nx `failure-tail` fixtures still carry the old restart wording.

## Cargo preparation custody cut tests (green)

Cause: stale fixtures, not the inline `concurrentEditV1(`/`staleImplementationV1(` edit and not a regression in the playground cut. The prepared-cut path (`🎛️commands/🛠️dev/📸️cut/🟦️.ts`) now requires an exact request with `--source-cut` (`requirePlaygroundCutRequestV1`), and `withPreparedComponentCutV1` (`✅️held/🟦️.ts`) now also expects the descriptor emitter preparation for an unpinned `generation3d` prototype request (`descriptorEmitterPreparedSelectionV1`).

Changed, `cargo/🛠️preparation/🧾️custody/📸️cut/🧪️tests/`:

- `🏭️batch.test.ts`: both `argv` fixtures end in `--source-cut` (7 failures "Exact React playground source cut request required" were in this folder's batch tests only because of this and, in the first run, a missing `SEMIO_TEST_ARTIFACT_DIR`, which the repo test runner sets and a bare `bun test` does not).
- `retained.test.ts`: variant `raster` instead of `generation3d`, so the held set stays the single fixture selection and does not need the emitter manifest ("Complete held component preparation set required").

Result: `bun test` on the folder with `SEMIO_TEST_ARTIFACT_DIR` set: 12 pass, 0 fail. No source file changed; the other agent's playground files were not touched.
