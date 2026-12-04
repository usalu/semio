ready to land: /Users/ueli/semio-wave-sp/1203/LR1/stage

LR1 (wave 1203/12), queued `LR1 ... U1c,LR1tc2`.
- Item 1 (nx graph): fence reach fixed in production (admitPool/acquireNamespace and publication lease directory now use repositoryOfStoreDirectoryV1, SQL-oracle test added); fixture and tests remapped to private-repo budgets; stale extracted-function tests moved to loadProductFunctionsSyncV1. 41 of 44 pass in overlay. REMAINING RED (owner decision): 3 isolated tests fail with "Foreign native image mounted inside the parent, not funded by it" - the private-repo products image (4 GiB) cannot fund the nested graph (3 GiB) + nx + leases images; budget sizing mismatch. The cascade (one rejected op closes the file's Original) is deliberate fail-closed design; in this file it was triggered by real stale tests, not an isolation defect.
- Item 2 (build inputs cold-workspace): real cause was a ReferenceError from missing module-level bindings, not P1's diagnosis; 4 pass.
- Item 3 (caller birth): yield turn needs >=50 ms elapsed; test waits turnMilliseconds+10. Not re-run in overlay.
- Item 4 (isToolsSetupAllV1): ports added; 85 pass.
- Item 5 sample: literal-deadlines and capped-files ratchets red because peers added files (not LR1).
- Incident: graph-purpose fixture under the ticket was briefly edited live via the overlay symlink and restored byte-identically (sha verified); the staged change holds the intended edit.
- LR1tc2 (typecheck fixes, 10 files) staged separately; live still carried the 3 test-file type errors when checked.
