# Retained Assembly Diagnostic Recovery

At 06:58 UTC the live cursor, reconcile job and fault enum again mapped assembly errors to `AliasCapacity`. The neutral duplicate fixture was still present, but its Rust consumer was absent. The in-flight Draw Wasm build had already captured its source inputs and entered compilation. This investigation staged the recovery in the ticket to avoid disturbing that build and its strict browser verification.

[Recovery patch](retained-assembly-diagnostic.patch) preserves the exact assembly refusal at open, allocation inspection and record placement. It also distinguishes a refusal sealing the candidate after retiring the previous shadow. Contention remains a yielded turn in both paths. Remaining capacity, document-read and value-copy failures can still report `AliasCapacity`; the patch changes diagnostic precision and leaves behavior and ceilings alone.

The Rust regression drives a real reconcile cursor, injects a duplicate record ID after presentation identity resolution and checks the exact refusal and the unchanged retained shadow. The existing neutral fixture repeats record 1. SQLite independently rejects that sequence under its primary key constraint. The repository-pinned Rust compiler parsed all four prepared source changes. The test executable and the browser diagnostic have yet to run. The current component build predates this recovery, so its result cannot establish an exact assembly refusal if it reports the old label.

## Live Diagnostic

The four checked changes are now in the live source. Pinned Rust syntax checking and the independent SQLite constraint oracle passed immediately before the guarded write. The unit test still needs a real native Cargo test run. The already-running browser host serves the earlier pinned guest and therefore cannot exercise the restored labels.

## Native regression result

The managed native reconcile-cursor test ran and passed all four `record`-filtered tests, including wrong-record ordinal and duplicate assembly record. These compiled and ran the real cursor crate, preserving the previous retained shadow under both faults. The native lane then retired the test executable, so a separate attempt to rerun all 34 tests by path could not start. No broader suite pass is claimed by this run.
