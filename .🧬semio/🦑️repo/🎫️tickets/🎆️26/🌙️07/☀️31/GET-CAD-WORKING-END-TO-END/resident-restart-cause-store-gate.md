# Resident Restart Cause Store Gate

The focused restart-cause suite reproduced three ENOENT failures and eleven passes. Each failing fixture called `failureRefusalV1` with a fresh temporary fleet store and immediately expected its mirrored failure file. The synchronous mirror intentionally refuses filesystem access until the shared store gate has a fresh successful probe; the production resident awaits `settleFailureMirrorV1` before constructing that refusal. The test harness had omitted this prerequisite.

The fixture now awaits the same real gate settlement using its own isolated store environment before testing the ordinary worker exit. The neutral corpus and worker evidence assertions remain unchanged. The focused real Bun suite passed 14 tests and 71 assertions with zero failures. No production slice-pool, authorization, store policy, live worker or watcher was changed.
