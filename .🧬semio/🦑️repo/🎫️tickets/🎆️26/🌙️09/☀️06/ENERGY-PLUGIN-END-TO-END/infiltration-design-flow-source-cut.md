# Weather-dependent design flow: isolated source cut

The product-owned air-exchange design-flow leaf contains a neutral vector schema, its seven cases, a TypeScript calculation and its focused tests. The leaf is intentionally **not imported by the native solver, model, UI, or interchange**. It owns a reference computation, not a released simulation capability.

The five design rates map to volume or explicit floor, exterior, exterior-wall and zone bases. A nonnegative absolute temperature difference, nonnegative wind, a schedule in [0,1] and four finite coefficients produce the documented polynomial multiplier. Invalid, nonfinite or overflowing values return invalid-input; a negative multiplier returns negative-multiplier instead of assuming EnergyPlus clipping. This limited domain does not establish density, schedule-clock, geometry-census or full EnergyPlus runtime parity. The schema here owns neutral test vectors, not the unmounted authored-model proposal in infiltration-design-flow.schema.json.

TDD: the focused Bun suite first failed on the missing source (run 20270101T074934582Z-1870-f9iymg), then passed 8 tests and 27 assertions (20270101T074955165Z-3918-qdnfgq). Ajv independently validates the product fixture against its schema (20270101T075010043Z-5799-62ej5v). The unchanged case bytes match the independently calculated SQLite vectors (20270101T074955146Z-3919-u4vvzc). These are equation-reference checks, not EnergyPlus execution. No native compile or runtime test was attempted under the existing capacity gate.

Remaining assembly: establish exact EnergyPlus negative multiplier and density behavior; author a shared persistent model schema and matching edits; bind real schedule/weather/geometry and source identities; implement the native kernel with bounded precompute and cancellation; mount exchange import/export without losing original fields; add actual end-to-end EnergyPlus and native execution; then expose authoring and run controls. Preserve existing ScheduledAch behavior and strict refusals until that work is verified.

Product source hashes:
- cases.json: f59dab2ddd9fc20ad475e9273281b4b5f5b47d17ed27fa71242b6c55f9fab0e0
- design-flow.test.ts: 28f66fb6dd8ca08afab816cb0ad3b03b3deefc011dc9d959da6943e52a9eb857
- design-flow.ts: 4f5201a2db28a7c47afc67ebe32a517df83f94c0582e50293e925b0a9478cc69
- schema.json: 541df83a4d820c855db1eb6a985ae1aa0fc6ba29fb2823b53bc287b39f8e5431
