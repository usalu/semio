# 🚪️ Private test repository: images are released when the test file ends

## Finding

My test runs left 8 disk images attached under my artifact folder. The harness promised to detach "on failure, timeout and signal" through `process.once("exit")`. Bun's test runner never emits `exit` or `beforeExit` (probed). So whenever the retirement of a private repository threw (here: the invocation was refused in a tree copy), its images stayed until a later test swept the same parent.

## Fix

`closePrivateRootV1` retires, asserts no image is attached and releases images and root in every case; the failure still surfaces. The dead `exit` hook is removed, the signal hooks stay.

Private repository tests 2/0 (rejecting and succeeding retirement). The leftover itself is not reproduced with real images; the test uses a plain directory. The session sandbox (`🧪️testing/🏖️sandbox/📁️root`) already releases in `afterAll`; other `exit` hooks in non-image code were not reviewed.
