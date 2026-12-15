# TCS6: pool silence, unmeasured booking, patch overlay flow, remote race

No cargo run, no git command. No flight was running (last: FLIGHT 83 LANDED 14:29).

## Done (test-first, each suite run with bun)
1. Pool silence: `createSlicePoolV1` takes `silence` (default `HOST_POLICY_V1.sliceSilence`, `null` = none). A live worker that reports nothing for the bound (`sliceSilentV1` on the last message time; the clock is held while the load is parked/growing/held) is ended with code `slice-silent`, workerCause "silent: ..." (fixed text, so three silent workers end the load as `slice-worker-failing`), and replaced. Texts: schema `host-slice-worker-silent` (en/de), `resident.slice-worker-silent` in build texts. slice-silence 4/0 x3.
2. Unmeasured booking: the schema (`sliceHostElasticity`) states no rule, only `hostShareBasisPoints` 7500 and `hostFloorMegabytes` 1536. One function kept, `sliceUnmeasuredBookingV1` = min(share of headroom, max(floor, prior)); the cap wins where headroom is below the floor; unknown availability books max(floor, prior). `sliceUnmeasuredShareV1` deleted (code, d.mts); pool wired with the closure estimate as prior and `hostFloorMegabytes` as floor. Fixture rows got `floor` (+5 rows), SQLite oracle updated; `📐️unmeasured-share` test rewritten to the cap rule (live 18827 MB case now books the 2048 MB guess, not 11048). unmeasured 3/0 x3, booking+slice-admission pass.
3. Patch overlay flow: `withPatchOverlayV1` in stage-run `🟦️.ts` (owned throw-away overlay: refuses an existing overlay, exclusive `.real` kept by physical identity ("patch real identity changed"), mirror with `patchLiveOmit` folders linked then removed when the live door runs it, door re-check ("patch live door changed"), `verify` + `verifyInputs(overlay)` before cargo, overlay removed afterwards). `stageCargoV1` detects `patch-stage.json`, refuses both inputs ("ambiguous stage inputs"), uses `patchCargoArgumentsV1(overlay, ...)` and `requireLiveDoor`. `stageRealFoldersV1` got an exclusive mode (keep always removed on exit). patch test 7/0 x3.
4. Remote race: `TestFileRemoteInputV1.signal`, remote client chains it into its controller; runner waits `testFileRemoteGraceMsV1` for the offer, then notices (`run.remote-grace`, en/de) and runs locally too; first finisher wins, the loser is aborted (remote by signal, local by capacity signal); remote adoption extracted to `adopt`. remote-race 9/0 x3; remote 26/0, native-evidence 6/0, store-full 3/0, running-budget 9/0 each x3.

## Verified by
bun test per file, 3 runs each (above). Library typecheck: the TCS5 config (`tcs3/lib9.tsconfig.json`) no longer exists, so I rebuilt library + shared-worktree (`🗑️generated/tcs6/lib.tsconfig.json`, 12 GB heap): 291 errors, NOT comparable to TCS5's 136 (different config, other lanes' edits). In my touched files: 0 errors (one pre-existing TS7016 in slice-pool `worker.ts`).

## Not done / notes
- Grace uses the unknown-duration default: the runner has no handle on the measured local duration (it lives in the checkout-test memo of the remote client).
- Pre-existing, not mine: plan-guard "worker ended from outside is restarted at the same size" fails with and without my booking change (verified with a probe copy of the old formula, removed); stage-run cargo fixture test needs the rustup toolchain (`cargo` not applicable to stable-aarch64); test-file main suite: routing-vs-Python and the on-purpose failing fixtures.
- Rust twin: none exists for these areas.

INSTALL REQUEST (TCS6): resident slice-pool 🟨️.mjs + limit 🟨️.mjs/.d.mts + quiet, schema texts, build texts, tests (silence, unmeasured-share, unmeasured fixture/test), stage-run 🟦️.ts + cargo 🟦️.ts + texts json, test-file run 🟦️.ts + remote 🟦️.ts + texts json.
