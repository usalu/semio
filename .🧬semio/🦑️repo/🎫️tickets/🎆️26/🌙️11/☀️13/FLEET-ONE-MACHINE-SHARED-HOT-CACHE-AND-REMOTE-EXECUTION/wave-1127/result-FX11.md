ready to land: FX11 (/Users/ueli/semio-wave-sp/1204/FX11/stage, after FX1b; 1 file; precheck OK; queued)

# FX11 (12/05): the remote-operation command test is hermetic

## Cause
- `runRemoteOperationV1` reads the live fleet table (`fleetWorkersV1`) to find the platform of a named worker whenever no `--platform` is given. The test "direct test-file requires verified worker results" passes `--on=g1-m04` without a platform and injects `replica`, `candidates`, `openSession`, `ship`, `execute` and `read`, but not `fleetWorkers`. The real fleet has no `g1-m04`, so `matches.length!==1` returns `unavailable: g1-m04` ("no worker could take the operation", exit 2). It is not a capability proof (WC1 / FV1); the dispatch never got that far.
- The first command test passes `--platform`, so it never reaches that read.

## Fix
- The existing `fleetWorkers` port of `RemoteOperationPortsV1` now gets a fake in the test: one worker `g1-m04` with `OSFamily=linux` and `Arch=amd64`. No new seam, no test-only flag, production code untouched. All zero-case and no-count rows of FV2a2 are kept.

## Proof (overlay boot-FX11, nice 15, transpiler cache off, direct bun `--timeout 120000`, pinned 3.14.4; chain FV1a2 + FV2a2 + FX1b applied; overlay deleted)
- Red (without the fix): 3 pass, 1 fail; "passed", expected 0, received 2.
- Green (with the fix): 4 pass, 0 fail, 94 expects (the FV2a2 zero-case vectors now actually run: `executed no case` line asserted).
- Stage-restricted tsc over the command `🟦️.ts` and its test: 0 errors in them; the only errors are untouched files (`📸️cut`, `📜️manifest`, `🗜️packed-table`, `🧭️discovery`).
- Note: the machine briefly hit EMFILE/ENFILE for bun; `ulimit -n 10240` and a `./` path fixed the run.
- Not done: no land check; live not edited.
