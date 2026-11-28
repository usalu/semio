# Result H124: H114 and H118 restaged on the live tree after H117 (staged, not landed)

Peers checked again at the coordinator's resume: landings.md has no new product landing since H117; stage files re-compared with live (all bases current).

Stages (scratch `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H124`), land order **A, C, B**:
| stage | content | `repo land check` |
|---|---|---|
| `stage-A` (H114 incl. H95) | 4 stale files re-merged on live after H117 (gates, operations catalog, help snapshot, land texts); snapshot test fixed; real-cargo oracle tests un-skipped | ALL GREEN (log checkA1.txt): tests 140 s, typecheck, 48 files |
| `stage-C` (new, 4 files, area land) | overlay holds project manifests named by the owner registry | ALL GREEN (checkC1.txt), land tests 35/0 incl. the new one |
| `stage-B` (H118 on live land code) | flow + command re-applied on live (verify kept, watch added), doctor test fixes, failure d.mts | all gates green except ONE test that only turns green once stage-C is landed (checkB4.txt) |

## A: snapshot red, root cause
Test, not code. `snapshotLanguagesV1` prints one language when `SEMIO_LANGUAGE` is en or de and both otherwise (no default language). The test copied `process.env`, and the runner/overlay sets `SEMIO_LANGUAGE`, so only one line was printed. Fix: the test deletes `SEMIO_LANGUAGE` from its child environment (18/0 now). Oracle fixtures (`💥️broken` tests + continuous) create their scratch under `SEMIO_TEST_ARTIFACT_DIR ?? tmpdir()`, the `hasCargo` probe and every `skipIf(!hasCargo)` are gone: the real-cargo tests run (15/0 and 19/0, no skips).

## B: three reds
- fleet-status: green in the overlay now (36/0).
- doctor probes: red on LIVE too (24/26, `repo test-file`), so not the stage; two stale tests fixed in the stage: capacity wrote a grant row without its `<id>.format` sidecar (the reader treats it as foreign: observed null), now `writeGrantV1`; storage mock had `grow`, production calls `lifecycle.resize`. 27/0.
- invocation "native bootstrap...": passes on live (9/9), fails only in the overlay: the root `📋️build-owners.json` names `♻️mit-bestand/🧺️demonstrator/📋️project.json`, which the overlay lacks (ENOENT). Root fix in stage-C: `landManifestFoldersV1` also copies every manifest the registry names inside a top folder the overlay does not hold (policy `overlay.ownerRegistry`, schema, test). `repo land check` runs the LIVE gate code, so stage-B stays red on this one test until stage-C is landed (same as H117). Not verifiable in a combined check.
- Extra: live typecheck was red from a peer drift (`ownerSourceOfV1` d.mts lacks `fields.dependency`); fixed in stage-B (one line).
- H118 conflict resolved by hand on the live files (H117's `verify` request/paths and mode kept; watch port, `enter()` stages and `observeOperationV1` re-applied).

## Notes
Stage-C's gates file overlaps stage-A's gates file (different regions): after landing A, land C with `--rebase`. Rebase script: scratchpad H124/rebase.py.
