# Cache GC Reclaim Failures (2026-12-14)

## 1. "Owned capture requires its original signal"
- Raised in `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts` (`captureOwnedCommandLiveV1`): a capture with `control` rejects an `options.signal` that is not `control.signal`.
- Cause: in `.../📥️opening/♻️reset/🧰️maintenance/🟦️.ts` five image ports (online kick, shard kick, shard lifecycle x2, in-place reclaim at the `reclaim-failed` phase of `reclaimRepositoryImageInPlace`) built `run` as `captureOwnedCommandV1(..., {signal: adapterSignal, control, output})`. The reclaim adapter's derived signal always differs from the control's, so the first `hdiutil` call failed (macOS image path; `rust` partition via the in-place reclaim).
- Fix: all five `run` ports now use `repositoryImageCommandRunnerV1(control, directory, output)`, which issues the adapter signal as a narrowed child control (`withRequestedIssuedResourceControlV1`) and passes only that control to the capture. The capture guard is unchanged.
- Tests: `.../♻️reset/🧪️tests/🎚️signal/🟦️.ts` (JSON corpus `🔣️.json` plus a source scan forbidding `{signal},control` beside a capture): 2 pass.

## 2. "still incomplete after the repair (tool registry): -"
- Not an empty missing list: `"tool registry"` was a placeholder pushed when `runToolsVerifyV1` exited non-zero, and the repair did not throw, so the reason was `-`. The real failing tool was never named.
- Environmental trigger in the run log: `chromium reads its pin from the installed playwright, which is not installed yet` (dependencies mid-restore), so `chromium` fails its pin verification and repair cannot fix it. It clears once `repo dependencies ensure` finishes.
- Fix: port `verifyRegistry():boolean` became `failedTools():readonly string[]`; the command parses the verify report and names the failing tool ids (falls back to `tool registry` only if none parse). The failure line now reads e.g. `(chromium)`.
- Files: `🧹️cache-gc/🛡️tool-pins/🟦️.ts`, `🧹️cache-gc/⌨️command/🟦️.ts`, test `🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` (new case; 14 pass).

## Not run
`repo cache gc` end to end (forbidden here); re-run after dependencies finish to confirm the rust reclaim.
