# Component Tempfail Retry Audit

Native 0024 cut e789bdb04e9d failed one wasm pass after an admission timeout, with 0/1 components linked and 0 staged. The full stderr in .cache/b/r/m/components/runs/wxPjvtb/l/cargo-prototype-00.log replayed through the real BoundedDiagnosticsV1 and produced the closed 101 admission evidence (run 20261213T134724955Z-30940-ivpqbe). The pass report has one failure, two post-pass stages, zero stage cache activity and no final provenance seal. The existing sibling machine report units.json records both stage names and their completion state.

The held snapshot path uses componentSnapshotPlanV1 → componentPassPlanV1; that returns only passes and no jobs, and sourcePlan only remaps pass paths. The actual component pass independently tests the complete streamed evidence, no cancellation, exactly one failed single pass, zero linked components and jobs, no stage failure, and the existing componentPassReplayStagesV1 requirement. It retains the current lane and returns the typed failure only after component driver finalization. The driver invokes the existing bounded tempfail retry around a freshly contained pass/input/compilation-capacity scope; no active compiler writer or registry reader spans the retry pause. Existing linked or stage publication, extra jobs, foreign compiler errors and cancellation refuse retry. The exact 0024 machine report confirms prototype-00 provenance and reclaim both completed successfully; these satisfy the existing replay-stage predicate. The captured report predates the new retry integration, so it does not prove a live retry occurred. No feature or capacity policy is bypassed.

Focused Bun diagnostics test: 7/7, 83 assertions, 20261213T134520191Z-28918-z24r4b. It covers the shared neutral corpus, mixed structured error and cancellation, replay safety, and the real bounded retry helper with an observed released mock custody and terminal compiler error. Driver module import passed 20261213T134434915Z-28541-ol5v9b. These are not an end-to-end rerun of 0024. No Cargo build was started.


## Exact existing stage projection

The machine report already stores stages with component, stage, ready/start/end and ok fields. Project only component, stage and ok to exclude paths and command bodies. The following real command returned the two successful rows in run 20261213T140105405Z-47466-s48bmy:

```sh
SEMIO_LANGUAGE=en SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never '/Users/ueli/Library/Application Support/semio/fleet/entry/native/repo' tools exec --light node -- -e 'const fs=require("node:fs");const r=JSON.parse(fs.readFileSync(".cache/b/r/m/components/runs/wxPjvtb/r/units.json","utf8"));console.log(JSON.stringify(r.stages.map(({component,stage,ok})=>({component,stage,ok})),null,2))'
```

No report production change is needed; the earlier statement that stage identity/state was unavailable was incorrect.
