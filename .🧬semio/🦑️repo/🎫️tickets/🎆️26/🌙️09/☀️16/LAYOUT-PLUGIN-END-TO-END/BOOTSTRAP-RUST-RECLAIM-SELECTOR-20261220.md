# Bootstrap Rust Reclaim Selector

The managed Bun run `20261220T125010071Z-35833-wb9eu5` exercised the imported production selector with the six neutral rows. SQLite `json_each` independently agreed on all six results. This result covers selection. The incomplete automatic reclaim handoff is described below.

The bootstrap selector read a missing Protocol constant, so exact automatic Rust reclaim could not resolve. Restored the authored command vector ["run", "repo-cache-reset:cache-reclaim-rust"] in the CLI schema.

All six existing neutral handoff selection cases agree with the schema vector; SQLite's JSON functions independently agreed with all six expected decisions. The repo test-file request for the full handoff suite remained queued and was cancelled; the TypeScript test itself was not executed. No build was started.

## Incomplete automatic reclaim handoff

The actual light Bun handoff suite fails at module linking: `automaticRustReclaimSourceCandidateV1` is absent from the snapshot door. Both fleet peers g1-m02 and g1-m10 have the same file and also lack the export. The test additionally imports absent `requireRustReclaimDispatchV1` from the bootstrap CLI. The live recovery plan has no `cache-image` variant, and the `repo-cache-reset` project manifest and script only declare namespace reset targets, with no `cache-reclaim-rust` target. There is no production caller of the proposed candidate function.

The requested automatic reclaim path is therefore an unfinished end-to-end handoff. No new selector bypass, retirement dispatch, or deletion authority was created; existing source-selection and retirement checks remain in place. The light test reports 0 passed and 1 link failure.

The coordinator independently ran the real imported `isRustReclaimOriginalSelectionV1` in managed Bun against all six neutral selection cases and SQLite `json_each`; run `20261220T125010071Z-35833-wb9eu5` passed.
