# RF3 (12/07): OV2a type error fixed, requeued

- Cause: tests file (volume/tests, line 27) compared an untyped array literal [plan.outcome,[...plan.actions],plan.refusal] to the oracle tuple; bun's toEqual inferred the narrow union element type and rejected [string,string[],string|null].
- Fix (no casts): the actual row is declared as the tuple type [string,string[],string|null] before expect, in /Users/ueli/semio-wave-sp/1207/OV2/a/tree/.../overlay/volume/tests.
- Proof: repo stage typecheck OV2/a passed (72 files, 0 caused; 18 errors elsewhere = live reds); repo stage test on the changed file 11/11 green. The resident/journal and cargo-workspace test failures are not in OV2a files (JW1a/GP1a); OV2a tests alone are green.
- Precheck (N=14): OV2a OK, AP1a2/AP1c2/AP1d2 OK.
- Queue: OV2a placed at line 6, right after WD3a TH2a TH3a LR1d LR1e.
