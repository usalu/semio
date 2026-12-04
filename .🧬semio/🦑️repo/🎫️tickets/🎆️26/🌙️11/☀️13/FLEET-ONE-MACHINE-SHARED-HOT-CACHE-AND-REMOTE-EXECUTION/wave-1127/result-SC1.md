ready to land: /Users/ueli/semio-wave-sp/1203/SC1/stage (stacked on the scheduler schema of A1/G1/N2; queue line `SC1 <stage> LP1b,N2b,G1,A1`)

# SC1 (1203): "lost pause evidence ... unreadable" before gate failures

## Finding
- 5 hits in land-B042503.txt, each next to "scheduler lost the job runner; resubmit" and "[repo] still working after N s". The record is not corrupt: `inspectWardenPauseV1` threw ENOENT (no receipt file or no `pauses/` dir because the runner was never paused) and the catch labelled it `unreadable`. So "unreadable" is the normal label for "never paused". The pause receipt writer is already atomic (`writePrivatePause`: wx temp file + rename); no format skew exists in pause receipts (the "older format 2 / newer format 3" lines belong to capacity grant rows, N2's area); no GC or pid reuse involved (reuse is the `subject` rejection).
- The real cause of the lost runner is a runner that stays silent more than 90 s while alive (blocked event loop at load 60-90): G1's `liveSilenceMs` fix. SC1 only repairs the misleading evidence so the next failure is diagnosable.

## Change
- Rejection `absent` (no pauses dir / no receipt): `unreadable` now means a failing read only; a damaged (torn/non-UTF-8/foreign JSON) receipt is `receipt`. Schema enums (warden pause, scheduler `lost.pauseEvidence`) gain `absent`.
- Law test `scheduler/tests/pause/absent` (3 tests): 11 fixtures (no dir, no receipt, torn half-write, empty, non-UTF-8, format 0, format 2, oversized, foreign shape, open dir mode, valid reused process) classified by the TS reader and an independent Python reader (`python3 -I`) identically; atomic publish never exposes a torn or unreadable state.

## Proof (overlay ~/.l/3f08/boot-SC1, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, ulimit -n raised)
- RED on the base reader (2 of 3 fail), GREEN on the stage (3 pass). Pause suites: handover 6, pause 19, identity 1 pass. tsc strict over the two staged .ts: no diagnostics.

## Not done
- Missing warden lock with a present receipt still reads `unreadable` (existing handover fixture case 0). Not changed, to avoid touching that fixture.
- Overlay deleted; no worker run.
