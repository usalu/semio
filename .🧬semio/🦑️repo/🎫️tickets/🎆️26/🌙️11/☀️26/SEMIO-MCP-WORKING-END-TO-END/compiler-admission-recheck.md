# Compiler Admission Recheck

The quoted idle wait in sdk-release-stock-config-1218.err is stale. Later in the same log, the broker reports growth to 1999 MB, and Cargo emits a non-fresh compiler-artifact for semio_framework_manifest_app_surface. Subsequent other compiler artifacts are also present. This establishes that this particular unit did not remain deadlocked; it does not establish that the overall release completed.

The admission broker subtracts non-compiler usage from its parent budget. Its rescueStalled path requests additional parent allowance for the first queued unit when its predicted usage plus foreign work exceeds the allowance but the compiler itself fits. A granted growth updates the parent allowance and schedules the queue. If an idle first unit remains blocked until the stall bound, the watchdog selects it for forced solo admission, subject to physical-room and warden rules. Existing broker tests exercise driver growth after arrival, tolerated growth and bounded exclusive queue drain.

No production change or new test was justified by this resolved observation. No native build was started and the active release was not interrupted. The log is live, so its later state can change.
