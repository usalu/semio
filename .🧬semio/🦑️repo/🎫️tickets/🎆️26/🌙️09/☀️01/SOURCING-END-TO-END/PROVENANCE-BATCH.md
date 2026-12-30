# Frozen checkout provenance batching

Each held-model recheck validates every model and then reads the authoritative snapshot ledger once for the complete batch. It verifies every canonical source row and digest, checks absent paths physically, and revalidates model controls and the frozen lane. Each later recheck reads the ledger again. Single-model snapshot checks use the same batch verifier; live checkout verification remains separate.

The neutral JSON fixture uses Node crypto as an independent digest oracle. The tiny physical checkout test checks single and batch agreement, a physically appearing absent path, changed ledger content on a later check, and duplicate source rejection. The held and producer fixtures check custody and that the batch verifier runs once for each of the initial, body, and final rechecks.

Validation: lightweight Bun tests passed: held and physical batch fixtures, 2 tests and 12 assertions; static-site producer fixture, 9 tests and 181 assertions. No compiler or browser was run. This source change followed the already sealed native snapshot, so that candidate does not include it.

## Reconciliation after Graph reader change

Frozen model readers and the already-held native path use the batch snapshot check and freshly held model rechecks, without comparing compiled descriptors to frozen authored sidecars. The Graph reader retains strict live provenance and byte equality of both authored descriptor forms. Source checks use the active phase, while each model control must descend from the acquisition parent. Native selection requires an explicit matching component-source digest. Focused held and producer tests passed: 10 tests, 193 assertions. These use mocked custody boundaries; compilation and the already-running native snapshot do not verify this later change.
