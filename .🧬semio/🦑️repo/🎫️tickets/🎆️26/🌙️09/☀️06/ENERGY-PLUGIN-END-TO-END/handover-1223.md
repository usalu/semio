# Handover, energy plugin, 2026-12-23 22:50 local

The goal (production-ready) is not reached. Read this first, then `fleet-coordination.md` (rules), `fleet-status.md` (log), and the three status files of engine, editor and browser.

## Verified by a run

| What | Result |
| --- | --- |
| Engine library crates | 15 of 56 compile. A further run had started 22 crates, results and ledger included, without an error when it was ended for BIM's link |
| Artifact crates | 5 of 96 compile (with tests) |
| TypeScript, under bun | 40 tests pass, both publication checks pass |
| Python and schema checks | 310 mutation kinds, 1241 handlers, 0 failed; 1240 snapshots and 620 diffs match the reference schemas |

Not run: any Rust test, BESTEST, speed, wasm check, component build, browser acceptance.

## Written, not mounted, not compiled

Order in `mount-plan.md` (binding). Waves in `wave-a.md`, `wave-b.md`. Ready by review: multi-edit, findings table, plan view, schedule chart, hide and isolate, empty-model guidance, sizing and setpoint hours, zone copies and storeys, library bundles, chart readout, colour by month, SI/IP, weather stored in the model, doors, parametric runs (three framework assumptions to prove first).
Needs a compiler beside it: compact move and the other compact mutations (`history-id-limit.md`).

## Next steps

1. Remove `.cache/energy-goal/no-cargo` when BIM's link is over. Refresh the locks offline.
2. Engine: check kernel, zone-hvac, sim; then tests of results, kernel, zone-hvac, comfort, economics, sim-unit-tests.
3. Artifact: `editor-check.sh` (79 crates), then the 17 crates behind the kernel group, then tests.
4. Recount the crate limits with the repo counter, then mount step by step.
5. wasm check, component build (hold snapshots with `hold-snapshots.ts`; BIM's link needed about 5 GB), acceptance suite, imported weather first.
6. Release BESTEST run and speed.

## Known gaps

- Own weather files cannot be used until the weather step is mounted; a linked local EPW cannot be read by a run (`link-read-local.md`).
- Hot water, plant, air loops, refrigeration: no inputs, reported as ignored (`hvac-inputs.md`).
- A document takes 8,192 operation ids; BIM's guard is not in live yet, it must be before a browser build counts as usable.
- BESTEST: 630, 650, 930, 950 have no reference, 960 is not implemented; EnergyPlus is not installed.
- 🔎️place-search/🟦️.ts is missing in the shared renderer (g1-m15-422).

## Hazards

- g1-server, g1-m16, g1-m17 and g1-m21 replaced energy files with older versions. `guard.py` saves versions in `.cache/energy-goal/versions` and restores provably old ones; it runs only while a session starts it every minute or two.
- `repo cargo` is refused when 🧰️tools/🔣️.json is not b734e440 (g1-m15-421).

## For the user

- macOS Local Network permission for Claude: without it no fleet and no remote cache.
- Which project has priority on this Mac, and pausing the energy work on the other machines.

## Added 22:55

- The fleet store /Volumes/semio-store (NFS, hard mount) does not respond; every access hangs without an error and a compile stands still with "0 running". Run local only: `SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off`, and for large crates `CARGO_BUILD_JOBS=1 SEMIO_COMPILER_PARALLELISM=1` (from BIM, not yet proven past the point where it hung).
- BIM's link not before 23:30 by its estimate. One energy run with one job is allowed beside it until BIM writes "near the link": the engine's kernel run.
- 22:53: every new `repo cargo` hangs on /Volumes/semio-store, through the launcher and through `bun ./📜️script.ts repo cargo` as well (process state U). Finder, the replica daemon and the fleet service hang too, so no sync runs either. The server 192.168.178.70 accepts connections on port 2049 from Claude's sessions again. The mount needs an administrator (`sudo umount -f /Volumes/semio-store`, or restart the share or this Mac).
- The missing 🔎️place-search module has arrived.
