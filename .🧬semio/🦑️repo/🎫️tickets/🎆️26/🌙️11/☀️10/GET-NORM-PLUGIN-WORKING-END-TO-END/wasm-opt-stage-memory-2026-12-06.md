# wasm-opt stage killed by the warden: stage memory admission (2026-12-06)

## What happened

`components describe norm ... --profile release --facet browser` ran under `repo capacity run --memory=3072`
(`SEMIO_COMPILER_PARALLELISM=1`). It compiled 1824 units, staged 5/5 components, then the optimize stage of
`semio-hub-norm-eurocode-materials-component` died with `signal SIGKILL`, and the whole pass failed
(`🗑️generated/release-live-build-3.log`, lines 33534 to 33600).

## Root cause (measured, not inferred)

The warden did cancel it. The cancel record is in `~/Library/Caches/semio/host-capacity/warden/cancelled/88248.abd0dc07.json`
and `warden.log` line 15058:

- kind `wasm-tool`, reason `danger`, ancestors `[150, 139, ...]` (the driver is below), `grantMegabytes` 3072.
- "it held 4123 MB, 1051 MB above its grant of 3072 MB; host 2553 MB available (guard 1638, danger 819)".

Three defects stack up:

1. **No memory admission for stages.** Compile units wait in the broker (`[admission] ... held back`:
   grant fit, `availableAdmissionV1`: warden level, shedding, swap, free memory). The post-link stages
   (`transpile`, `optimize`, `browser`) only wait for jobserver tokens (`withNativeBuildStageCapacityV1`), which count
   CPU slots and say nothing about memory. A stage that needs 4128 MB (wasm-opt of a 105 MB core, as the broker
   estimates it: 768 + 32 MB per input MB) started under a 3072 MB grant on a host at warden `danger`.
   The `io` stages (`model`, `complete`, ...) and `describe` additionally hold no token, so the run counter showed
   "5 stage(s) running" while only the token holders were heavy; nothing bounded their memory either.
2. **A warden cancel of a stage was never recognised as one.** `retryComponentPassWardenV1` wraps the whole pass and
   re-enters it only for a `HostWardenCancelledErrorV1`. The driver builds that error in exactly one place: the
   cancelled unpublished Cargo child of a single warm pass (`componentPassWardenCancelV1`, requires
   `!firstStageFailure`, `!linkedComponents`, `!staged.length`). A stage failure is a plain
   `Error("wasm-opt failed for ...")` with the `SIGKILL` text in its cause, so `retryComponentPassWardenV1` rethrew it:
   the retry exists, it just never saw this failure. (After 232 minutes of compiling, with the unit cache and the
   stage cache holding everything, a retry costs minutes.)
3. The post-link budget cap (`postLinkMegabytes` 2048 for the 16g class) would have hidden the real need if the
   stage had reused `postLinkColdMegabytesV1`; the estimate for admission must not be capped (observed 4123 MB,
   uncapped schema estimate 4128 MB).

## Fix

New module `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧮️stage-memory/`:

- `🧬️schema/🔣️.json`: `Policy` (per-stage estimate `baseMegabytes + megabytesPerInputMegabyte * input MB`, or
  `postLink: "wasm-opt"` which reads the admission schema `Policy.postLink.tools`, so there is one declaration of the
  wasm-opt cost), bilingual held-back message, and the closed schemas of the test corpus.
- `🟦️.ts`:
  - `stageMemoryBytesV1`: recorded peak of a comparable input (the unit ledger rows `…@wasm_opt|post-link|…`,
    `stageMemoryPeaksV1`) first, else the schema estimate.
  - `decideStageMemoryV1`: the compile-unit law. Fit in the grant beside running stages with `admitWaitersV1`
    (first come first served, reservation for the first that does not fit, backfill; a stage larger than the grant
    runs alone), then the host law `availableAdmissionV1` (warden level, shedding, swap, free memory, idle wait-out).
  - `createStageMemoryV1`: the live ledger. `hold(request, signal, body)` queues, polls every admission poll
    interval, logs `[admission] stage S of C is held back ... / ...` in English and German (grant reason from the
    schema, host reasons through `formatAdmissionHeldV1`), is cancellable, releases on failure.
- `NativeBuildStageContextV1.memory` (component-pass): one ledger per driver run, budget = the job grant
  (`parentCompilerMemoryAllowanceBytesV1`) or the broker memory share less its reserve, host = warden state +
  `hostAvailableBytesV1` + the swap rate of the timeline.
- `ComponentModuleWorkV1.memory`: `transpile` (raw component bytes), `optimize` (per core, inside the cache `produce`, so
  a stage-cache hit or a fleet-offloaded stage never takes local memory) and the probe (`browser`) are held.
- Warden retry of a stage (`🧯️warden-retry`): `componentStageWardenCancelV1` converts a stage failure into
  `HostWardenCancelledErrorV1` only when its command died by `SIGKILL`/`SIGTERM`, this process did not abort it, and
  the warden wrote a cancel record below this pid since the stage started. `componentStageReplayV1` allows the retry
  only while no `browser`/`complete` stage completed (nothing published). component-pass throws that error (after
  `holdLaneForRestart`) so `retryComponentPassWardenV1` re-enters the pass after the warden calms
  (`requeueMaximumAttempts` 3, `requeueCalmMaximumSeconds` 300).

## Behaviour on the failing run

On the retry the materials core (predicted 4128 MB > 3072 MB grant) is still admitted alone, but only when the host
has the room (`fits`: free memory less 15 % margin) or after the idle wait-out with a calm warden. At `danger` it is
held with a bilingual line instead of started and killed.

## Tests

- `🧮️stage-memory/🧪️tests/🟦️.ts`: 15 decision cases and 2 five-stage scenarios in `🧪️tests/🔣️.json`
  (language-agnostic, closed by `🧪️tests/🧬️schema/🔣️.json`, validated with Ajv), an independent Python oracle
  (`🧪️tests/🐍️.py`, re-implements the decision and replays the scenarios in virtual time), the schema estimates, and the live
  ledger (five stages never more than two at once under a 3 GiB grant, waits for a calm host, cancellation, release on
  failure).
- `🧪️tests/warden-retry.test.ts`: stage cancel authentication and the requeue of a stage failure.
- No third-party scheduler library exists in the repo or the python toolchain (simpy, ortools, scipy are absent);
  Ajv validates the corpus and the Python oracle is the independent second implementation, as for
  `🎟️admission/🧪️tests/🧯️available`.

## Known limits

- The cold estimates of `transpile` (512 MB + 16 MB per input MB) and `browser` (384 MB + 8 MB per MB) are not
  measured; only `wasm-opt` is calibrated (4128 against 4123 MB). They are schema values, replace them with
  measured peaks once stage peaks are recorded in the unit ledger (nothing records stage peaks yet; only the wasm-opt
  rows written by the broker for post-link units are read).
- Running stages count as fully unrealised against the free host memory (no resident size is sampled per stage),
  which is conservative.

## Verification (real results)

Run directly with the pinned bun (`bun test ./<file>`), because `repo test-file` never got a capacity slot or was interrupted on the loaded host:

- `🧮️stage-memory/🧪️tests/🟦️.ts`: 7 pass, 0 fail. First run had 2 failures, both test defects, not admission bugs:
  1. the corpus schema used a relative `$ref` Ajv could not resolve; it is now `#/definitions/Corpus` and the test supplies the definitions;
  2. the scenario with a 4128 MiB `wasm-opt` over a 3 GiB grant: that stage ran alone (allowed), the 2-way concurrency came later. The assertion compared the alone peak to the grant. It now checks the peak of stages that run together (`sharedBytes`), which stays within the grant; the Python oracle agrees with every verdict and scenario.
- `🧪️tests/warden-retry.test.ts`: 11 pass, 0 fail (includes the stage cancel and requeue test).
- `tsc --noEmit` (pinned TypeScript 5.9.3, root tsconfig, only the edited files and their imports): no errors in the stage-memory module and tests, `warden-retry`, `component-pass`, `driver-stages` or `commands`. Three errors remain in untouched files (`death-note`, `warden/🟦️.ts` line 211, `test-file/🟦️.ts`), not caused by this change.
- Not done: `repo test-file` itself and a release build with the fix.
