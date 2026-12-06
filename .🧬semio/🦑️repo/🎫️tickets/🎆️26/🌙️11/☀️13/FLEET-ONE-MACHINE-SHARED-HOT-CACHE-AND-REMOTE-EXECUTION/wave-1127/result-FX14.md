ready to land: FX14 (after FX12b), queued, precheck OK; both seal reds are stale test expectations, no product change

# FX14 (12/05): the two seal reds unmasked by FX12b

Proof: overlay of live plus the simulated landing of the chain closure of FX12b (24 stages, 471 files: RR4b, FX12b and everything they stack on; 6 unrelated library/build paths conflicted with in-flight landings and stayed live), `repo stage test` at nice 15, transpiler cache off, pinned python 3.14.4. Overlay, proof stage and logs deleted; no live file touched.

## Red (chain without FX14)
Seal file: 11 pass, 2 fail (258 s).

## 1. "artifact after-seal": stale expectation (close-at-seal order)
- Cause: commit 759 moved `session.close()` into `closeReleaseProvenanceV1` (seal, recheck, close back to back), so release stages publish only after the receipts exist (`provenance:seal`). The log line "compiler provenance sealed" now follows the publication. The test edits the staged artifact after that line and still expected "receipt not published, run rejects". Probe: receipts 1, run resolves `["seal-a:release"]`. The artifact guard itself is intact: `close()` still runs `recheckStagedArtifacts` right after `seal()`, before any rename.
- Fix: fixture row `artifact after-seal` now `publishesReceipt:true`; new row `artifact after-observation` (edit before the sealed close) keeps the refusal and no-receipt coverage; `expect(sealed)` is now `publishesReceipt` (sealed is logged only once published).

## 2. "edited primary span pair": stale expectation (batch split)
- Cause: the driver plans `release-app` as `release-app-b0/b1`: each cdylib is predicted at the 2 GiB `component` bound, the pair needs 4 GiB, the 3 GiB law image gives a 3.2 GB budget. Warm retry is `retryWarm = retryWarmPlan && pass.id === plan.passes[0].id`, so a split plan never retries and `rememberAdmission` records nothing; the first failed span is then judged by `failedPassConcurrentEditV1` (mtime after start) and throws `SEMIO_CONCURRENT_EDIT`. Probe: `DBGB [["release-app-b0",2147483648],["release-app-b1",2147483648]]`, `admittedDigests` empty.
- Fix: the failed-span run funds the image per package, `storageBytes: packages.length * realImageBytes` (single package unchanged at 1x), so the pair is one batch and the retry law applies as the fixture states.

## Green (chain plus FX14)
Seal file: 14 pass, 0 fail (13 plus the new row), 561 s. `repo stage typecheck` of the seal file: passed, 1 error elsewhere not counted.

## Stage
`/Users/ueli/semio-wave-sp/1205/FX14/stage` (2 files, after FX12b): seal test and its fixture (no other queued stage holds either). Precheck FX14 OK. Builders in `/Users/ueli/semio-wave-sp/1205/FX14/` (`chain.py`, `mkproof.py`, `put.py`).
Note: a plan whose components do not fit one storage batch gets no warm retry (product limitation by design: "a single warm pass"); not changed here.
