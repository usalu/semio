# Plugin group entry ownership

The ShellHost group lifecycle and settings panel imported a missing `group-entries.ts`. No copy of that module was present in the live tree or available local source cuts. The restored helper starts with catalog entries, adds retained entries absent from the catalog, and overlays live manifest tags and dependencies and the active module URL. Loaded-only entries remain present even without a known URL so group dependency safety can see their edges. Availability lookup returns the matching source row, propagates source errors and stops promptly on cancellation.

The neutral JSON vectors and JSON Schema cover precedence, retained and loaded-only plugins, missing live metadata and active dependencies. Ajv validates the fixture; SQLite independently checks tag precedence, and the existing graphlib-backed group planner proves a live-only dependent prevents unsafe unload. The initial focused test failed on the missing source (run 20261226T220221055Z-60980-2n0hb1); the group entry and planner tests passed 12 cases and 26 assertions (run 20261226T220506843Z-3392-a85u6l).

Real BIM preflight reached 2,013 modules and cleared the original lifecycle import, but found one independently authored missing worker-wire close receipt module (run 20261226T220357947Z-85558-srebsz). No other subsystem was edited.

The later live lifecycle owner changed from per-id lookup to a single `availableGroupEntries` snapshot. The helper now returns a cancellable source Map and excludes hub catalog-only instances from local metadata. Current schema/Ajv, SQLite and group-planner suites passed 20 tests and 43 assertions (run 20261227T003024890Z-90909-i2e726); the missing-export red run was 20261227T002734705Z-43642-0wlbif.
