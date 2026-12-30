# Site elevation action trace

The installed Pages build was observed to leave the demo site at 1650 m after entering 1660 m and executing Change Site Elevation. This is a result for that installed build only; it does not establish current-source behavior.

The current action definition is schema-derived: ChangeSiteElevation accepts required numeric newElevationM, with minimum -300 and exclusive maximum 8900. Its mutation diff checks that range, returns a no-op warning only when the value equals the current elevation, and otherwise emits SitePatch.elevation_m. Thus 1660 m is valid and should create a patch against 1650 m.

The current action catalogue maps the aggregate variant through ENERGY_ORIGINAL_ACTION_FACTORY to ApplyNativeMutation and retained original admission. The current action factory unit test exercises a mock String receiver, not the actual ChangeSiteElevation receiver or browser-to-persisted-archive path. The cold mutation fixture covers setting elevation, but alone cannot demonstrate that the real action input is received, admitted, projected, and persisted in the running browser. A current build and an end-to-end assertion on both the action result and reloaded archive are required before attributing the installed failure to current source or declaring it fixed.

Relevant source: energy model editor commands/🛬️action/🦀️.rs and commands/🦀️.rs; energy model schema mutations/📍️site/⛰️change-elevation/🔺️diff/🦀️.rs and 🧬️schema/🔣️.json.

The retained native producer is generated from the same scalar-field schema recipe. Its singleton derive checks finite values and schema bounds, projects the original model site branch, reads and selects the recipe field elevation_m, and constructs the inverse from the prior value. This supports the expected source-level binding but is not a runtime proof of the complete route.
