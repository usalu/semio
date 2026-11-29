READY: SP/H201/stage-H112
READY: SP/H201/stage-H151
(SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad)

# H201: restage of H112 and H151 on current live
Staged at /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H201/stage-H112 and /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H201/stage-H151 (stage.json lane H201, all bases = live as of 02:3x).

## stage-H112
- Conflict: unit-cache broker client (`broker/🟦️.ts`). Stage renamed `exchange` to `attempt` (+ renewed-link wrapper `exchange` for probe/recall); live (H172/s1 era landing) widened the reply union with `"queued"` for the new `awaitsAdmissionV1`. Merged: `attempt` and the wrapper `exchange` both accept `"queued"`; live `awaitsAdmissionV1` kept (queue op answered through the non-renewed path).
- Three other files (resident schema, resident client plan mjs, unit-cache schema) 3-way merged without conflict onto live; bases re-hashed.
- Added per-file needs row for the unit-cache test file (real cargo builds): managed `rust` + `cargo-orchestration-headroom` in test-file policy `🔣️.json`, so a loaded machine answers "not verified" instead of a 240 s timeout.

## stage-H151
- Budget rows dropped: the stage's three file-budget rows named scratch kit scripts of the ticket (heap/w3/w8), which are not product files; they made the table fail (out of path order / files gone). The stage no longer touches the table (no budget raised).
- Typecheck: `script-inputs/🟨️.d.mts` (live) declared the gate option as `{grantBytes; footprintBytes}` while the staged code reads `admissionBytes`; staged the d.mts with `admissionBytes(): number` (2 places). The footprint test's full-gate fake (line 318) now carries `liveBytes, admissionBytes, basis, declaredBytes, peakLiveBytes`.

- Footprint test (live, also red on live on a 16 GB worker): 'a cold part engages the farm, a warm part does not' failed because live's lean-slice plan forces `engage` on any host below the serve size; the test now names the plan limit off through `PLAN_STAGE_POLICY_V1` (deterministic on every host).
- stage.json title was empty; set.

## Proof (stage files overlaid on live, python oracles/fixtures carried)
- Typecheck, both stages cumulatively (real land typecheck test through the H172 window, budget-table mutex held, table restored byte-identical): PASS, 1 test, run on the coordinator (no worker had headroom: 'no-idle-machine'/'queue-timeout' after 8 attempts; load 13 at the time, one process). An earlier identical run before the footprint-test edit passed on worker g1-m07 (85 s).
- Tests, 13 files, 11 on worker g1-m07 and some locally (repo test-file fallback): broker-renewal 4/0 (H112), plan-share 5/0, renewal 11/0, taken-memo budget 5/0, owner-run lifetime 8/0, owner-release 4/0, read-share 17/0, footprint declare 4/0, footprint main 54/0 (after the fix; ran locally), footprint live 5/0, per-target 9/0, per-target-plan 2/0 (listing order in the log), service-restart-law 4/0. Total 0 failing.
- Not covered: the real-Cargo unit-cache test file (not run; the new needs row makes it 'not verified' when the machine lacks managed rust or memory headroom); no full `repo land check` (train); file-budgets tests unaffected (stage no longer touches the table, they were not re-run); the stage-H151 slice driver kit (T/🧰️scripts/H151) is not landed.
- Land order: independent of each other (file-disjoint), either first.
