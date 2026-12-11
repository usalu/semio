# Component Pass: Fleet Slot Wait While a Lone Local Compile Holds the Grant

Log: `🗑️generated/cutp-1.log`. Code: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts` (`runPassesInJobSlotsV1`, `attempt`).

## Evidence (cutp-1.log)

- 21686: 3 local slots, up to 23 fleet slots, "a fleet job reserves 512 MB here".
- 21691: `prototype-00-lean` starts on a fleet slot, reserves 512 MB, final placed on a worker.
- 23511/23512: the same pass needs 3584 MB beside the controller, the parent grant carries 512 MB, no wider grant came; "runs alone now with the whole rest of the grant".
- 25405: `prototype-24-lean` waits, 0 worker slots (correct, `fleet-busy`).
- 26108, 26149, 26215, 26285, 26358, 26420: still "waits for a fleet slot (0 fleet job(s) run here, 6/11/9/6/8/3 worker slot(s) fit a final right now; a worker slot is free and the small local footprint fits)". Self-contradicting.

## Root cause (two defects)

1. Gate. In `attempt`, the fleet route was taken only if `fleetVerdict.admit && footprint <= remaining()` where `remaining()` is the parent grant minus every reservation. A pass that runs "alone" reserves `min(required, remaining)`, i.e. the whole rest of the grant (here 512 of 512 MB). Afterwards `remaining()` is 0, so the 512 MB footprint of a fleet job never fits and every further pass is kept off free workers, although a fleet job is a light cargo process (its compile runs on a worker) and has its own host-memory gate (`admitFleetComponentJobV1`: free memory above the floor). The lone fallback therefore held a local-reservation token that blocked fleet dispatch of all others, serialising the pass queue behind one local compile.
2. Status. The wait event reported only `fleetVerdict` (`fleet-fits`, "a worker slot is free and the small local footprint fits") and had no notion of the grant check that actually blocked it. It also chose `waitsFor` from the fleet/local verdicts, so a grant shortage could print "waits for a fleet slot" or "either".

## Why prototype-00-lean needed 3584 MB locally

Not silent. The pass was admitted `fleet-only` (`strictFleet`, `placement: "fleet-only"`); the admission broker refuses every unit it cannot place on a worker with `fleet-placement` (`🎟️admission/🟦️.ts` ~1113-1119) and records `placementFailures`. The pass then throws `FleetPlacementFailedErrorV1`, the runner gives the fleet slot back and requeues it for LOCAL admission only (`retries`), where it needs `peak + footprint` = 3584 MB against a 512 MB grant and falls to the alone path. The trigger in this run was fleet saturation (the later lines show 0 worker slots at line 25405; the fleet is shared and `repo fleet status` had 58 idle workers only at build start). The degradation was, however, invisible in the log: the requeue emitted no line. It is by design (never compile in unreserved memory) but must be visible.

## Fix

- `ParentComponentMemoryV1.reserve(megabytes, beside=false)`: `beside` books a fleet footprint past what is left.
- Runner counts lone local compiles (`aloneHeld`). While one runs, a fleet job is admitted by its worker slot and the host memory gate alone and is booked beside it (`reserve(..., beside)`); the lone compile no longer starves the fleet. When no lone compile runs and local reservations really leave less than the footprint, the pass waits with new reason `fleet-grant` and new wait kind `grant`.
- New texts (en+de, schema first, `🧬️schema/🔣️.json`): `reasons.fleet-grant`, `waitingGrant` ("waits for room in the parent grant, not for a worker"), `requeued` ("could not place its final on a worker, so it queues for a local slot"). `FleetJobEventV1.kind` gains `requeued`, emitted when a placement failure requeues a pass. Reason texts now fill `{free}`/`{footprint}` themselves.

## Tests

`🧪️tests/🛰️alone-fleet/` (`🔣️.json` cases, `🐍️oracle/🐍️.py` independent Python model of the route, `🟦️.ts`): lone compile with free worker -> fleet; lone compile without worker -> waits; local reservation with room -> fleet; local reservation without room -> waits with `waitsFor=grant`, `fleet-grant`, free 416 MB, wording checked in en and de; requeue text en/de. Existing suites (`job-slots` base, `🌐️fleet`, `🎟️parent`, `🧍️alone-queue`) still pass.
