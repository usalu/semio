# Pre-Change Regression Result

The trampoline test run pinned snapshot `99297144fd95` before the retry implementation and ended with exit 1: 24 tests passed and three failed. The new green-install busy-retry test failed, as expected for the pre-change code. Two other tests also failed: a nested partition pin test and a green-generation adoption test. The runner reported 15 source files changed while the run was in progress, so this result applies to its captured snapshot only.

A new `repo test-file` run was started against the updated worktree and was waiting for promotion capacity at the last observation. It must finish before the retry or its cancellation behavior can be claimed verified.

The current worker view reported `loop-failed` with a missing checkout-snapshot volume policy import. The named path is listed in the Git index, which does not by itself prove the file was present when the sidecar loaded it. The live resilience attestation-support module also lacked the `roleClosureV1` export imported by resilience at the time checked. Both are separate source consistency failures from the busy-retry test.
