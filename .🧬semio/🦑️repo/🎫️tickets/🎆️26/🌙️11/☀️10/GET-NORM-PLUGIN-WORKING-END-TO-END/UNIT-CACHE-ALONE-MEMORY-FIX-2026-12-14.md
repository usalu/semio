# Unit-cache refusal on a single machine: cause and fix (2026-12-14)

## Symptom

`puzzle-wasm` (`repo ./📜️script.ts wasm` of the puzzle plugin) failed twice in the release acceptance on a unit
(`semio_framework_value_original_aliases`, before that `semio_framework_trace_memory_testing`) with
"needs more memory than this machine carries ... compiles here alone" and
`[admission-tempfail] ... parent memory wait limit reached ... after 143 s`.

## Cause (two defects, the estimate itself was right)

1. The unit needs about 618 MB, far below the 16 GB machine. The broker log line just before shows the real reason:
   "waits in the broker queue (place 1 of 3): the 2 running units hold 1430 MB of the 1417 MB budget; waited 124 s".
   The broker refused it after `bounds.tempfailMilliseconds` (120 s) with exit 75 (EX_TEMPFAIL) so that Cargo ends,
   frees its unit locks, and the build is run again with the finished units kept.
2. That rerun exists for `repo cargo` builds (`retryArtifactCompilerTempfailV1`) and test executables
   (`retryCargoBuildOnTempfailV1`), but the browser WASM build (`buildWasmWebV1`, runs `wasm-pack`/`cargo` through
   `runAdmittedCargo`) ran Cargo exactly once. The exit-75 line was the only failure, yet nothing ran the build again,
   so a build that only had to wait for its sibling units failed. With no fleet (401) there is no other way out.
3. Misleading text: `settleRefusedUnitV1` offered the refused unit to the fleet with the `beyondHost` option, which prints
   "needs more memory than this machine carries and waits for a larger one" and waits 20 s. That is only true for units the
   gate classified as beyond the host (those become `alone` earlier). A broker-queue refusal of a 618 MB unit is not that.
   It burned 20 s and mislabelled a queue wait as a size problem. The "143 s" is the 120 s queue wait plus these 20 s
   against the same 120 s deadline.

## Fix

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts`: now the single home of
  `ADMISSION_BOUNDS_V1`, `onlyTempfailV1`, `tempfailPauseV1`, `retryWhenTempfailV1` (moved from the repo product so the
  framework WASM build can use them; importers updated, no re-export layer).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts`: new `retryWasmCargoOnTempfailV1`; `runAdmittedCargo`
  (both the `cargo` and the `wasm-pack` branch) runs again after the doubling pause (5 s .. 30 s) inside the 45 min
  `queueMilliseconds` budget while the run failed only on tempfail units (bilingual report each time). The post-link
  admission lease is released between runs, so sibling units finish and free memory, finished units are kept by Cargo.
  The run port got an `onLine` sink to see the Cargo output. Other failures, cancellation and an exhausted budget rethrow.
  The machine stays safe: no limit was raised and the memory guard is untouched.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts`: the fleet offer of a
  refused unit no longer passes `beyondHost`, so no false "larger machine" wait and message.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts`: only imports the moved items.
- Importers: `⏳️admit/🟦️.ts`, `📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts` and its test, the refused-unit test.

## Tests

- New `🕸️wasm-build/🧪️tests/tempfail-retry.test.ts` (2 tests: reruns with pauses and reports, no rerun on other failure /
  exhausted budget / cancellation).
- `admission.test.ts` adjusted for the new binding. Passing: tempfail-retry 2, refused-unit 16, recovery 7, admission 5.

## Installation

The change is TypeScript run from source by `repo` (bun); no Rust or native binary changed, so no `repo-mcp:install` is needed.
`repo --version` succeeds.

## Evidence of the build

See the end of this file.

## Follow-up 2026-12-15: why release run 13 still failed

Trace: job `puzzle-wasm` (`🏢️semio-tech/🎡️play/📋️project.json`) runs `repo ./📜️script.ts wasm` in `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust`,
which calls `buildRepositoryWasmWebV1` (repo policy) and then `buildWasmWebV1` -> `runAdmittedCargo` -> `retryWasmCargoOnTempfailV1`
-> wasm-pack. That is the single path of the wasm and web builds (the vite prepared engine uses the same `buildWasmWebV1`).

Finding: the retry DID run. The log shows 8 runs of wasm-pack (`[INFO]: Compiling to Wasm` eight times) over 53 minutes; the
last run was tempfail-only again and the 45 min budget (`queueMilliseconds`) was exhausted, so the last error was rethrown.
Two real defects:
1. Silent: `buildWasmWebV1` got no `report` from `buildRepositoryWasmWebV1` (the local `report` there was not forwarded), so the
   bilingual retry line was never printed. Fixed: the retry always reports, to `opts.report` or else to stderr.
2. Starvation: the build grant was 580-1430 MB for units of 600-1800 MB, so units ran one at a time and every cargo run made
   only a few units of progress before the next 120 s wait ended it; each rerun also replays every warning (100k+ lines).

Root fix (queue progress): the broker heartbeat now carries `progress` (units the broker finished). The Rust wrapper counts its
120 s `tempfailMilliseconds` from the last change of that number, so while siblings of the build finish and free memory no unit
sees a tempfail; a queue that stands still still ends after 120 s, no limit and no memory guard was changed.
Files: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/` `🟦️.ts` (heartbeat), `🦀️.rs`
(`verdict_progress`, `await_admission`, test `a_queue_that_makes_progress_is_never_a_tempfail`), `🧬️schema/🔣️.json`
(`VerdictV1.progress`, bounds text), `🧪️tests/⏳️waits/🟦️.ts` (heartbeat has `progress`);
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts` (always report).
Note: `repo --tool=semio run @semio-tech/puzzle-plugin:wasm` is no valid proof target: it is refused with exit 75 (1269 projects, over the 1000 budget).

## Build evidence

Not achieved here. `repo --tool=semio --workers=off run @semio-tech/puzzle-plugin:wasm --configuration=release` never left
its first phase ("Reading the project graph slice"): the capacity gate held it for over 60 s with "6553 MB requested,
minimum 2048 MB, 1351-1366 MB available above the 3276 MB floor, 2 active grants" because other sessions held the host
memory (a 1.7 GB bun of another run, the Claude app, the replica daemon). I cancelled my own queued run (SIGINT) rather than
leave it queued. The retry path is proven by unit tests only; the coordinator's acceptance run is the first real build.
Expected log line on a unit that again waits too long: "units waited too long for compiler admission ... running the build
again in 5 s (run 1)" prefixed with `[puzzle/board]`, followed by the units compiling once their siblings finished.

## Build evidence 2026-12-15 (follow-up)

Not achieved: the real build did not reach its first compile. The host was not idle (another session ran an MCP staging cargo build with
queued unit growth requests; 2-6 active grants), so the graph-plan request of `repo --tool=semio --workers=off run
@semio-tech/puzzle-plugin:wasm --configuration=release` waited more than 20 minutes in the capacity gate ("1200-1300 MB available above
the 3276 MB floor, 5809 MB requested, minimum 2048 MB"). Additional finding: that target was refused with exit 75 before (1269 projects, over
the 1000 default budget); a row `@semio-tech/puzzle-plugin:wasm` (1450) was added to
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json`; the tool runs a promoted snapshot, so it
takes effect from the second run after the edit. Without `--tool=semio` the default tool (nx) fails in `nx:authorizers`, unrelated to this fix.
Verified instead: `repo test-file` of `tempfail-retry.test.ts` (2 pass) and `⏳️waits/🟦️.ts` (10 pass, heartbeat has `progress`).
The Rust test `a_queue_that_makes_progress_is_never_a_tempfail` and the changed `await_admission` callers are written but NOT compiled or run
(`repo test-rust` was queued behind the same gate and cancelled). Rerun when the host is idle:
`repo test-rust -- <admission>/🦀️.rs` and the wasm target above.
