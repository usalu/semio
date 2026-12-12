# Result TFX (12/11 ~21:00): `repo test-file` pool died with "File is outside the checkout"

## Cause
Under the default source-snapshot mode the pooled run is a process standing in a snapshot lane (cwd, `SEMIO_WORKSPACE_ROOT`, `REPO_ROOT` all the lane). The command receives a localized environment whose `SEMIO_WORKSPACE_ROOT` names the live checkout. The pool spawned its children with that environment (workspace root = live) and `cwd` = the command root. The child then resolved its relative file against its cwd (the lane) while its accepted bases were the live checkout only: the "root = live, cwd = lane, no lane among the bases" case of `resolveTestFilesV1` (the 2026-12-06 failure), so every child refused with `File is outside the checkout`. Single files and `SEMIO_SOURCE_SNAPSHOT_MODE=off` never hit it. Proven with `ps eww`/`lsof` on a real run: parent cwd/roots = lane, child `SEMIO_WORKSPACE_ROOT` = live.

## Done
- `🧵️pool/🏃️run/🟦️.ts`: children now get the working directory of this process and take its workspace roots (`workspaceEnvironment` of the snapshot origin schema) over the localized environment. The unused `root` parameter is gone (call site in `⌨️command/🟦️.ts` updated). New ports `cwd`, `own`.
- Setup-fault fallback: a child that ends non-zero, with no verdict and never reported a test (no progress file, `testFilePoolSetupFaultV1` in `🧵️pool/🟦️.ts`) ends the pool (other children cancelled), notices `run.pool-setup-fault` (en/de added) and returns nothing, so the caller runs all files serially. A verdict-less child that did report progress stays a failed file; timeouts and cancellation are unchanged.
- Tests (`🧪️tests/🧵️pool/🟦️.ts`, 17 pass): setup fault gives files back (not admitted) vs failed rows (admitted); child cwd/roots come from the process, not the localized environment; real-process test: two real files of the live checkout (`📍️roots`, `⏱️running-budget`) through the installed `repo` as children via `runTestFileCliV1`, asserting the pool ran (no fallback) and both pass. That last test is the one that fails in snapshot mode without the fix.

## Verified-by
- `SEMIO_SOURCE_SNAPSHOT_MODE=off repo test-file -- 🧵️pool/🟦️.ts`: 17 pass.
- Default (snapshot) mode, 3 real files in one call (`📍️roots`, `⏱️running-budget`, `🔭️tool-binding`): the fallback reached the lane first (the lane lags the live tree by minutes): pool child fails, "ended before it ran any test; ending the pool and running the files one after the other", all 3 passed serially (51.9 s). Three more snapshot-mode 3-file calls up to 21:08 (16 min after the roots edit) still ran the pre-roots-fix pool code in the lane and passed via the fallback each time (22-41 s).

## Not done / notes
- NOT yet seen in snapshot mode: the roots fix (children take the process cwd and workspace roots) running through real children. Its proof is the real-process test (it fails in snapshot mode without the fix, passes with it) and the diagnosis by `ps`/`lsof`; the lane had not picked up the edit when I stopped. Whoever next runs a multi-file call after the lane advances should see `[test-file] 1/N ... passed` lines without the `ended before it ran any test` notice; if the notice still appears, the cause is something else and the fallback keeps runs working.
- The snapshot lane picks up edits only after its base advances (minutes); a debug edit restored within one run never reached it. Take that into account when verifying in snapshot mode.

## INSTALL REQUEST (TFX)
None: the pool is the bun/TS door, not embedded in the installed binary.
