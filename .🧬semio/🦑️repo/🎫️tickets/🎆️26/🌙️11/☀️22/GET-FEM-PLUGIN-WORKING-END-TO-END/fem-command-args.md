# FEM command args (`act.*` via command bar / Command panel) - cmdact

Verdict: all failing `act.*` rows were harness defects or cascades of them; no product defect in args submission, arg resolution or dispatch. No product code changed. The 10:37 evidence (`matrix-v3-1037`) predates the harness redesign fixes (`lib.mjs` 14:55); the reruns below use the current harness.

## Per-row verdicts (10:37 failures)
| Row | Cause | Class |
| --- | --- | --- |
| 3D addBar/addFrame/addSolid/refusals (locator.click 8000 ms) | old harness did not resolve the Command-panel surface (selectors before the redesign); with the current `verbSurface` all pass | harness (already fixed) |
| 3D addNodalLoad/addMemberUdl/addAreaLoad (no effect, 72 s) | same stale surface/arg order; pass now (execute 6-7 s) | harness |
| 2D addBar (execute disabled) | `chooseOption` picked the first regex match; id `n1` also matched a longer option so start == end, form invalid. Now picks the shortest matching option | harness (`lib.mjs chooseOption`) |
| 2D/3D setSelfWeight, 2D/3D setResultDisplay (no effect, 61-72 s) | `caseId`/`sourceId` are free-text args. 2D labels load cases by name, so `refId("Load Cases")` fell through to clicking a row (selecting a load case opens no inspection) and returned a stale id (`chs76`, a section). Invalid id -> Execute stays disabled -> wait 70 s. `refId` now reads the id from the row's DOM id (`...:loadCase4:live`) | harness (`lib.mjs refId`, `checks-model.mjs`) |
| 2D addRegion (execute disabled) | check sent `name/outline` args; the declared command takes `x,y,width,height,materialId,thickness,meshSize` (declared surface is the source of truth) | harness (`checks-model.mjs`) |
| 2D clearSelection/selectAll/setSelectionMode/scaleSelection | cascade of the stuck setSelfWeight wedge; pass on a clean page | cascade |
| C5 (Results rows after setResultDisplay) | not run here; `setResultDisplay` now leaves Results on the second case (Source Dead Load -> Live Load, image changes, 2D 16 s, 3D 1.3 s), so the cascade premise is gone | cascade |
| 3D setActiveExample (House) | still FAIL on the 10:37 wasm: House results surface reconcile fault, already fixed in Rust (see `shell-regression-1129.md` item 2), needs the next wasm | product, wasm pending |

## Product observations (no defect)
- 2D/3D `caseId` args are free text (`ActionArgDef::text`), not comboboxes; fine, but the 2D tree shows no case id, so ids are only visible in the row DOM id.

## Reruns (current harness, 10:37 wasm)
- 3D `--only act.`: all PASS except `setActiveExample` (House, wasm). Selection rows, load rows, refusals, setSelfWeight, setResultDisplay PASS (`🗑️generated/cmdact/s3.log`, `v3.log`).
- 2D: addNode/addBeam/addMaterial/addSection/addSupport/addNodalLoad/addMemberUdl/addAreaLoad/addLoadCase/addCombination/setAnalysisSettings/setGranularity/translate/rotate PASS (`s2.log`); addBar/clearSelection/selectAll/setSelectionMode/scaleSelection PASS (`t2.log`); setSelfWeight/setResultDisplay PASS (`u2.log`); addRegion PASS (`v2.log`); setActiveExample PASS (`w2.log`). 2D `unknown-reference-refusals` PASS (`s2.log`).
- Not re-run in 2D after the final harness edits: the full sequence in one session (each row verified on a fresh page or in `--only` subsets).

## Changed files
- `matrix-v3/lib.mjs`: `chooseOption` prefers the shortest regex match; `refId` reads ids from the row DOM id (deduped) before falling back to selection.
- `matrix-v3/checks-model.mjs`: setSelfWeight/setResultDisplay use `refId("Load Cases", 1)`; addRegion args follow the declared command.
- Probes (inputs): `matrix-v3/ca-selfweight-probe.mjs`, `matrix-v3/ca-case-probe.mjs`.

READY (TS live)
