# Detached central-air inverse export readiness

The draft targets only the existing 17-owner single-zone constant-volume fan and electric-heating topology. The live export refusal and native release are untouched. `central-air-export-owner.rs` is a detached, unwired Rust owner assembled by `central-air-export-owner-generator.py`; it has not been typechecked or tested through the actual public exporter. It is not ready to mount. Full model schedule-consumer census and exact-cut owner integration are still required; an older assembled patch no longer applies to the present reporting owner.

## Identity and schedule contract

The native reader materializes canonical loop/design/manager IDs 6000/6001/6002, zone 1 and nodes 1/2. The detached admission requires those IDs and the reader-generated loop and manager names. Schedule IDs are retained by their `Schedule <id>` names. Because the native design does not retain the imported heater/terminal always-on association, the draft intentionally chooses the lowest distinct, eligible, unused constant-one schedule. It refuses to generate a schedule if none exists. The sample retains IDs 11, 12 and 13; it does not claim to reconstruct an absent historical association. Existing `semio Any Number` limits must be the exact continuous, dimensionless two-field record.

The current native writer emits that limits record rather than `{}`. The detached reader and Python oracle now accept both equivalent unbounded forms, rejecting extra restrictions. Regenerated importer assembly remains detached.

## Evidence

- `central-air-export-inverse.schema.json` and fixture define 17 supported/refused normalized cases, checked with Ajv and a SQLite admission oracle. `central-air-export-inverse-check.ts` checks schema and detached Rust grammar (run 20261230T022514704Z-60147-0d161p). This is not a Rust typecheck.
- `central-air-export-inverse.py --simulate` tests a template-backed inverse transaction and independently re-imports its 17 owners: 17 cases, six atomic collision/limits refusals and 24 nonfinite values passed. Local EnergyPlus 25.2 converted and simulated two generated epJSON cases: 192 detailed fan samples at 250 W for 300 Pa and 666.666667 W for 800 Pa (run 20261230T022456439Z-57618-763cn3). These runs validate the detached template, not the native Rust writer or a BEM-versus-EnergyPlus simulation comparison.
- Updated raw graph oracle passed 23 graph and exact notice-ownership cases (20261230T022456443Z-57619-z8uxii). Importer assembly Rust grammar and 23 native scenario branches passed (20261230T022456443Z-57616-o28rjg).
- Source-admission preflight with the importer and gbXML test-isolation overlays admitted the actual test closure at 25 files, 229959 bytes and 3945/4000 active lines (20261230T022423975Z-53159-i6hqgy). That leaves only 55 active lines of headroom.

Next: complete the full native field and schedule ownership census; rebase the contributor into the actual export owner with atomic mutation and strict unsupported-shape refusal; run focused native tests after release capacity is free; and compare the actual writer output with EnergyPlus conversion and simulation before considering a guarded mount.
