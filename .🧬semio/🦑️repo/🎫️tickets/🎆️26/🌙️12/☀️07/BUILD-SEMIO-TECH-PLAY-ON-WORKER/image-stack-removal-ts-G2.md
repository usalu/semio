# G2
- Deleted cas tests host-bound-cap, allocated, owned-volume (image-volume subject gone).
- Deleted checkout-snapshot tests base-of.test.ts, silence.test.ts (subject gone).
- Restored non-image compactReplicaStoreV1 in disk-recovery real.
- names.py rescan: remaining hits unrelated to images (claim-records, wasm tempfail, sealed, remote-cache, io ports).

## H1: typecheck errors fixed (not re-run)
Fixed: gate contract `sweepImages` port; retirement-backend `childSuperseded`; boot recovery act `workspace` target branch; component-pass `reconcile` port now optional + `admissionReserveBytesV1` import; `checkoutShortParentV1` extra arg in reset users; ready `readyNoSpaceEvidenceV1`; disk-recovery `native-shards` collector (+ sites fixture, schema-index entry); cache-gc runner `hostBlocksV1`/`reclaimNoteV1`/`hostAllocationV1` and command `charges` port; storage and whole tests: restored `validate`/`original`/`control`/`capsule` helpers; workspace-cleanup local-outputs `abandonedOpenIdleMilliseconds` restored in schema.
Left, not ours (in-flight peers): compile-health failures/repository policy, file-events `fileEvents` policy, graph-state wanted server arity, tempfail-retry and startup tests (untracked), job-slots/limits/unit-ceiling/renderer-forecast/waits/short-origin test typing. Dead optional `charges` port remains in cache-gc runner.
