ready to land: TG1b (/Users/ueli/semio-wave-sp/1205/TG1b, 7 files, queue line 1, in solo.txt) and TG2b (/Users/ueli/semio-wave-sp/1205/TG2b, 16 files, line 2, after TG1b). The precheck prints `TG1b OK` and `TG2b OK`; `FX18g` and `GVF1b` (after TG1) now name TG1b.

# TG3 (12/05): why TG1 was refused, and TG1b / TG2b

## 1. The two failed gates of TG1 (land-TG1.txt, 15:50)
- Typecheck: `typecheck.compiler.failed {"reason":"The operation was aborted"}` after 743 s. An abort under load is infrastructure, not an error of the stage. TG2 as staged did not cover it (it only excused a timeout of the live baseline, and `unverified(error)` in the gates only knew `code === "timeout"`). Fixed in TG2b, see 3.
- Tests: 4 reds named "caused by this stage" (the three in the task plus `running-budget` "cargo waits for the scheduler before capacity ..."). They are NOT caused by TG1:
  - Static: TG1 touches `suites/run` (child stdout to stderr for the function, launcher and type-check children), the land typecheck baseline module and its schema. None of the four test files imports them. bun writes its pass/fail lines to stderr anyway; none of the four tests reads a child's stdout.
  - History: the same Bazel snapshot test and the caller-birth tests were red in `land-H468f.txt` (2 Dec, a different stage, no TG1), where the caller-birth ones were already "red on the live tree too" and Bazel "green on live" - the same flip.
  - The failures in `land-TG1.txt` are deterministic environment faults of the land overlay, not slow timeouts (0.7 ms, 34 ms, 340 ms): remote-operation got worker fault `behind` ("no cut published" of the checkout replica) where `failed` was expected; caller-birth: `Cannot destructure property 'host'` of the repository compiler store; running-budget: a budget of 34163482 ms where 12563482 ms is expected (it is grown by the class history of the cache, which differs between live and overlay); Bazel: a snapshot-contention `expect(...).toBe(true)`.
  - Measured, direct bun 1.4.2, `--timeout 120000`, pinned Python, one APFS-cloned overlay of live `🧰️framework` (workspace links in `node_modules/@semio-tech` retargeted to the overlay) with a script-process envelope (`.tfr-envwire.ts` style) and `SEMIO_TEST_ARTIFACT_DIR`; 3 runs each, live versus live+TG1 (TG1's bases equal live bytes, so the overlay is the exact merge):

| test file | live (fails per run) | live+TG1 |
|---|---|---|
| caller birth | 6, 6, 6 (pressure recovery red every time) | 6, 6, 6 |
| bazel | 3, 3, 2 (the named snapshot-contention test red 2 of 3) | 2, 2, 2 (named test green 3 of 3) |
| remote-operation | 1, 1, 0 (a different test each time) | 0, 0, 0 |
| running-budget | 2, 2, 1 (other tests than the named one) | 2, 1, 1 |

  - Conclusion: every red is as red or redder on live as with TG1; the two named tests that flip (Bazel, remote-operation) flip on live. They are overlay/host-state dependent and flaky, not caused by TG1. Nothing was fixed in TG1 for them: TG1b is TG1 byte for byte (new id only).
  - Fidelity limit: direct bun is not the land's runner and lacks its full harness (6 caller-birth tests need the runner's compiler store and fail on live too), so this shows "not worse than live", it cannot show green. The `suites/run` change itself is not exercised by direct bun; it is judged by the static argument above and by TG1's own banner test.
  - Risk: TG1 touches the test-file runner, so its affected set is huge (4641 s of tests) and reaches these overlay-sensitive files again; a refusal on the same names would again be a flake. TG2b makes an unverified result retry; it cannot make a red flake unverified.

## 2. Restage
- TG1b: copy of TG1; every base still equals live (checked file by file just before queueing), so no merge was needed. TG2 was "conflicting" only because TG1 had left the queue, so its chain bases (TG1's tree files for `🔬️typecheck`, `🧬️schema`, tests `🔬️typecheck`) had no predecessor.
- TG2b: copy of TG2, `after` TG1b, chain bases on TG1b's identical tree. Other bases equal live. Title 194 characters.
- Queue: lines 1 and 2 (`TG1b`, `TG2b TG1b`); `FX18g` and `GVF1b` after columns TG1 -> TG1b; `solo.txt` TG1 -> TG1b. Not in flight (no START without END for any of them). Precheck: `TG1b OK`, `TG2b OK`, `FX18g OK`, `GVF1b OK`.

## 3. TG2b covers an abort of the stage's own typecheck
- `🔬️gates/🟦️.ts`: new `landCompilerAbortedV1(error, cancelled)`: true for a refusal `typecheck.compiler.failed` (code `failed`) whose `reason` names an abort (`abort`/`aborted` as a word), or for a bare `AbortError`; false when the land itself was cancelled (`ports.signal.aborted`) and for every other compiler failure (`exit 2`, other keys, "aborting" inside another word). The gate's `unverified(error)` is now `code === "timeout" || landCompilerAbortedV1(...)`, so the existing path applies: fleet retry, then gate `unverified`, verdict `unverified`, cause `host`, result `refusal: infrastructure`, `causes: ["host"]`, the train requeues without a restage.
- Tests (stage test file `📒️baseline/🧪️tests/🛟️unverified/`): language-agnostic table `compilerFailure` (6 rows, schema `CompilerFailureCase` added to the baseline schema), independent Python model reads it (regex on words, no TypeScript), plus a gate-level test with the real `refuseTypecheckV1("failed","compiler.failed",{reason:"The operation was aborted"})`: unverified/host/infrastructure/retry-later, and `exit 2` stays `caused`.
- Proof (overlay of live + TG1b + TG2b, direct bun): unverified test file 7/7 (was red first: the gate-level case before the rule, here fixed after correcting my own over-strict assertion about a notice line), typecheck baseline tests, baseline tests, `🚫️unanswered-test-file`, `🎭️stage-run` all pass; the land main test file `🧪️tests/🟦️.ts` passes completely (earlier TG2 run had 3 host-bound reds). No stage-restricted tsc was run for the new code (host load 55-62, slot wait); the test file imports the new export and the stage test run type-strips through bun only. The typecheck of TG2b is the land's own gate.

## Notes
- Overlay and generated logs deleted; no live file written, no hard link, no git write. Once I killed my own duplicate driver script by recorded pids and their direct children with `pkill -P <recorded pid>` (not the forbidden pattern kill).
- Scripts: `T/🧰️scripts/TG3/{runtest.sh,drive.sh}`.
