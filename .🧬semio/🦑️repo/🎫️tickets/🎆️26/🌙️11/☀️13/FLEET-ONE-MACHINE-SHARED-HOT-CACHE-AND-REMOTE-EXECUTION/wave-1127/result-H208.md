READY: SP/H200/stage-A then SP/H200/stage-B (typecheck passed worker g1-m07 65.6 s, 04:31)
(SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad)

# H208: repair of H200 stage-A and stage-B
- stage-A: door-board test table rows typed with `DoorAskV1["reason"]|null` (type imported from the module's .d.mts); no casts. All 10 stage-A bases still equal live.
- stage-B: live `script-inputs/🟨️.mjs` now carries H151 (`admissionBytes`). Re-merged: live bytes plus the three H200 edits (import of `🫀️work-beat`, docstring, `noteInferenceWorkV1();` first line of `yieldInferenceV1`); diff against live is exactly those three hunks. Base refreshed to 106a05a5...b9ae9; `"after": ["stage-A"]` added (live schema has it).
- H164/stage-6 dependency: none. Stage-A bases equal live, which still has `maximumStalledHandovers`; stage-A does not touch that line. Both stages stand on plain live; no need to land H164/stage-6 first.

# Proof
- Typecheck, stage-A + stage-B cumulative (T/🧰️scripts/H208/tc.sh = H189 tc.sh with lane H208; slot + budget-table mutex held; real land typecheck test): PASSED on worker g1-m07, 65.6 s. Budget table restored byte-identical (budget-restored-identical), mutex released.
- Tests on workers: door-board 8 pass / 0 fail (g1-m07), custody bounded-door 12 / 0 (g1-m03), script-inputs beat 1 / 0 (g1-m03).
- Not rerun (unchanged, passed in H200): custody tests, yield holder, work-beat. Never ran: repo land check.
