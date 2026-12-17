# Compiler admission starvation, dev-server28 (2026-12-16)

Evidence: `🗑️generated/claude-1214/dev-server28.txt`. Code: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/` (`🎟️admission/🟦️.ts`, `🎟️admission/🧬️schema/🔣️.json`, `🧩️component-pass/🟦️.ts`).

## 1. "does not fit the grant beside the driver" (line 17410)

Not an off-by-one and not the 1024 to 1792 MB root grant change. The unit was admitted and compiled (line 17411).
- The first growth asked for `predicted - grant` (190 MB, 430 to 620 MB) and ignored the driver's share (`nonCompiler()`).
- The beside-the-driver growth (`overheadGrowthTried`) only ran when `grown === undefined`, so after any growth it was skipped.
- The fit check `predicted + nonCompiler() > grant` then held (620 + driver > 620) and, for a cold unit, demoted the unit to `serial` (solo run). The message was true but the demotion was the bug: one growth ask too few.
- Fix: the overhead growth runs also after a growth and merges both growths (the old code would have overwritten and leaked the first release).
- The grant change 1024 to 1792 MB is not the cause. The 1707/1645/1456 MB "budget" figures are 1792 minus the live driver share (85 to 359 MB).

## 2. Waits of about 15 minutes (17410 to 32934)

The two lines belong to different runs; the first unit was admitted at once. The real stall at 32905 to 33044 is a queue-throughput problem at warden `danger`:
- Nothing runs, so the head is held until it has waited `stallMilliseconds` (90 s) since its own request, then forced solo. Release was only checked on a 10 s tick.
- Every unit behind the head waited its own 90 s, because only the head can be forced. Units past the second were selected at 120 to 130 s, which is after the wrapper's 120 s tempfail bound (`ADMISSION_TEMPFAIL`, a heartbeat check at 30 s steps). All four selected units (`value_source_hold`, `pack_json_source_sink`, `mutation_inputs`, `job_native_decode`) failed this way.
- Fix (broker):
  - `releaseStalled` now also runs when a unit finishes, after `schedule()` has admitted anyone who fits.
  - A solo episode: once a stall release happened, the next head is released as soon as nothing runs. The episode ends when the queue empties.
  - `stallMilliseconds` 90000 to 45000, so stall + 2 publish ticks + heartbeat stays inside the tempfail bound (law test).

## 3. The tempfail re-run and the hard failure

The re-run does happen (lines 21084 and 33056: "running the build again in 5 s"). The final hard failure is a driver crash, not a tempfail:
`TypeError: undefined is not an object (evaluating 'diagnosticsPath.replace')` at `📣️diagnostic.ts:21`, called from `🧩️component-pass/🟦️.ts` in `recompileSettlingCargoLockV1`.
- `firstFatalCompilerDiagnosticV1(pass, write, diagnosticsPath)` gained a required third argument, but the call site still passed two.
- It crashed on the first compiler-message error of a later attempt, which killed `playground:stage:boot-components` with exit 1.
- Fix: the call site passes the path of the `cargo-<pass>.log` it already writes (`diagnosticsPath`).

## Tests

All run with `bun test ./<file>` from `🎟️admission/🧪️tests`.
- `🧑‍✈️driver-share/🟦️.ts`: second growth by the driver's share (85 MB), no "beside the driver" line. Passes.
- `🧱️danger-solo/🟦️.ts`: stall bound inside the tempfail bound; 1 and 4 units admitted at danger; a later arrival follows at once. 4 of 4 pass. The follow-at-once test fails without the episode.
- `🧩️component-pass/🧪️tests/💥️failures/🟦️.ts`: new test for the diagnostic path. It could not run: `node_modules` is a dangling symlink (the `.cache/b/d/m/j/...` store is gone), so `repo test-file` fails to load vitest. Transpile check only. Needs `repo dependencies ensure`.
- Regression check: `🧯️available/🎫️broker`, `🔁️overhead-livelock`, `🐕️watchdog`, `🥇️keep-place` still pass.
- `🧊️cold-class` has 2 failures that predate my edits (the tolerance logic of the concurrent `admissionAloneV1` work skips the 30 s overhead ask the test expects). Most other suites need `ajv` from the missing store.

## Follow-up: dev-server33, `semio_plugin_registration` (wasm32-wasip2)

Evidence: `🗑️generated/claude-1214/dev-server33.txt`, lines 26196 to 26446.

Finding: this was not a tempfail that failed to re-run. The run correctly ended hard because of genuine compile errors in another unit.
- Line 26383: `error: could not compile semio-plugin-actor-host (lib) due to 4 previous errors`, plus E0433/E0425 at 26352 to 26373: `semio_framework::kernel::document_original` and `HostRequestCompletionId` were not found.
  - A peer's concurrent edit of `🎠️kernel/🦀️.rs` was in flux. The kernel now declares both (`pub mod document_original;`, `pub struct HostRequestCompletionId`).
- The registration tempfail was collateral. After the actor-host failure, Cargo printed "build failed, waiting for other jobs to finish". The queued registration unit then hit the 120 s wrapper bound (lines 26221 to 26244).
- The rule that decides on a re-run is `onlyTempfailV1` in `🎟️admission/🔁️tempfail/🟦️.ts`. A run is repeated only when at least one unit waited too long and no other failure exists. An `error: could not compile ... N previous errors` line is a different failure, so the run ended hard. This is intended: re-running cannot fix a compile error.
- The later lines "needs more memory than this machine carries" and "NOT RUN ... after 131 s" are the tempfail tail of that same unit:
  - The wrapper exits 75 for both a queue tempfail and a parent-memory refusal, so `settleRefusedUnitV1` in `unit-cache/🔁️refused-unit` treats a queue tempfail as a refusal beyond the grant.
  - That produces the misleading "needs more memory" wording, a short fleet offload, and the NOT RUN line.
  - Its budget (`retryStarted` plus 120 s) was already spent by the first wait, so no second local attempt starts. The result stays tagged `[admission-tempfail]`, so `repo cargo` classes it as a tempfail. The message wording is a cosmetic mislabel, not a cause of the failure. I left the 75 exit shared, because splitting it needs a coordinated change of the Rust wrapper, schema and unit-cache.

Was it right to tempfail rather than admit solo? Yes here. At 127 s one unit still held 1311 of 1332 MB of the budget (place 1 of 4). A unit waits behind running work and is only released alone when nothing runs. The idle-queue case is handled by the solo-episode and 45 s stall fixes above, with the `🧱️danger-solo` tests.

No other `repo cargo` caller was found that skips the tempfail retry. The wasm32 component pass and the hub build use the same `runCargoPassAttemptsV1`, and the re-run did happen twice in dev-server28.

Test added: two vectors in `🎟️admission/🧪️tests/⌛️deadlines/tempfail.json`, built from this log:
- a waiting wasm unit with the unit-cache NOT RUN line and nothing else failing: re-run;
- the same lines beside the genuine actor-host errors: hard failure, no re-run.

`bun test ./⌛️deadlines/🟦️.ts` passes (10 tests). Recommended next step: retry the dev server; the kernel exports are present now.
