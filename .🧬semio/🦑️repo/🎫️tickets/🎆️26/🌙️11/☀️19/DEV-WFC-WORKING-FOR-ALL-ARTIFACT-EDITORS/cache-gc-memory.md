# cache gc: repeated runs and 4066 MB reservation (2026-12-22)

B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`

## Cause

Repeat. The starter is the self-warden of the fleet-collect worker (`relieveFleetCollectPressureV1`, `B/🧺️fleet-collect`) in the `ready` role of the build-agent sidecar, not the idle loop or an admission hook. It starts `repo cache gc` when the volume is below the fleet-collect floor `cacheImageReserveBytesV1` (41 GiB here; a different budget than the soft 26.8 / target 31.7 GB of the cache ledger). The volume held 37.5 to 37.7 GiB. It repeated every 20 minutes whatever the outcome, and sooner because the cooldown lived in memory and the role restarts on every code edit (requests 18:34:10, 18:38:00, 18:40:55 UTC, log `.cache/f/sidecars/build-agent.log`).

4066 MB. The global class `phase:assembly` holds two samples (Dec 20 and 21, ratio 6.4, "assembly" of 47 and 68 minutes) from `framework-os-mcp-rs:build` runs that built everything before their first phase mark. That learned size was applied as a floor to every command that was not phaseless. `cache gc` (operation `maintenance`) plans no graph and sends no phase mark, so it never left assembly and never shrank. Its own 16 samples peak at 214 to 540 MB.

## Change

- `B/🌡️host-capacity/🎯️planned-commands/🟦️.ts`: `UNPLANNED_OPERATIONS_V1 = ["maintenance"]` and `excludedPhaseClassesV1`. Maintenance ignores `phase:assembly` and `phase:plan`, keeps `phase:rebuild`, and records no such samples. `B/🌡️host-capacity/🟦️.ts` uses it. No policy number of the capacity ledger changed; a later rebuild still asks through the existing resizer.
- `B/🧺️fleet-collect/🟦️.ts`: pure rule `fleetCollectPressureVerdictV1`. Below the floor and after the cooldown it runs again only if: less than one step free (really low, never suppressed), floor changed, last run did not complete, last run gained at least a step, free space fell a step below what was left, or `agedMilliseconds` passed. Step = `casPartitionBudgetV1(total).cushionBytes` (existing). The attempt is remembered before the request is written.
- `B/🧺️fleet-collect/🔌️real/🟦️.ts`: the record is kept in `.cache/f/fleet-collect-pressure.json` (atomic, survives restarts).
- `B/🧺️fleet-collect/🧬️schema/🔣️.json`: `PressureRun`, message `worker.pressure-settled` (en, de), and one new value `agedMilliseconds` = 6 h (equals `collectorBackoffMaximumMilliseconds` of cache-gc), because holds and leases expire with time only.
- New tests: `B/🌡️host-capacity/🧪️tests/🧹️maintenance-phases/` and `B/🧺️fleet-collect/🧪️tests/🔁️pressure-repeat/` (fixtures from the observed data, Python oracles).

## Tests

- New on the changed code: maintenance-phases 2/2, pressure-repeat 4/4.
- On the old code: admission case fails with 4061 MB (expected below 1024); replay of the observed restarts fails. The fourth pressure case (refusing store, one try per cooldown) guards behaviour the old code already had.
- Existing 21 files (fleet-collect, host-capacity core, phases, admission, shrink, planned-grant, root-command, agents): identical results before and after. Already failing before: admission 2, agents 1, shrink 6, planned-grant 6, `🌡️host-capacity/🧪️tests/🟦️.ts` 7, `🔄️stale-daemon.test.ts` 1 error. After the last small edit only the fleet-collect main, cache-images and pressure-repeat files were rerun (all pass).
- Not run: type check, cargo, builds, a real `repo cache gc`.

## Observation (18:52 to 19:07 UTC, change in place at 18:52:30)

- One self-started collection: 18:55:41, 38.7 GiB free. It did not run: `the shared fleet store has not been probed yet`, 6 s after the role restart. The old code consumes the cooldown the same way.
- The ready role restarted again at 19:05:13 and started no second collection (inside the cooldown). None up to 19:07. Because the record has no completion, the next one is due after 19:15:41.
- No real `cache gc` ran in the window, so its new reservation is not observed. `repo cache gc --dry-run` at 18:55 logs no assembly floor ("119% of the default from 11 earlier runs"); the 18:53 dry run, before the sidecar roles had restarted, still logged 2304 MB.
- The verdict `unchanged` (no repeat after a fruitless completed run) is covered by tests only.

## Open

- `phase:assembly` still floors graph commands from those two outlier samples.
- A self-started collection in the first seconds after a restart can fail on the unprobed store and then waits one cooldown.

## Undo

`patch -R -p1 < "$T/cache-gc-memory.patch"` (changes the working tree only; check first that nobody edited these files since), delete the two new test folders and `.cache/f/fleet-collect-pressure.json`.
