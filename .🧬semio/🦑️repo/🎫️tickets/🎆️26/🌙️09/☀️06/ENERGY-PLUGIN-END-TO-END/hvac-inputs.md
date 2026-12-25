# HVAC inputs, model side: state for a successor

2026-12-23. Stopped by the coordinator. **Deferred, not part of the one schema change.** Nothing is mounted and no Rust
was compiled or tested; only the two Python scripts below ran. Authority for shapes and rules: `hvac-schema-steps.md`.

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`, `S` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `A` = `S/🧬️schema/🧬️mutations`.

## Finished: 3 mutations (Rust, unmounted)

| Ledger | binaryTag | proto | kind | folder under `A/🚿️shw-system` |
| --- | --- | --- | --- | --- |
| 752 | 352 | 982 | `change-shw-system-loss-coefficient` | `🧣️change-loss-coefficient` |
| 754 | 354 | 984 | `change-shw-system-ambient-temperature` | `🌡️change-ambient-temperature` |
| 755 | 355 | 985 | `change-shw-system-peak-draw` | `🚿️change-peak-draw` |

Each has payload schema, descriptor, payload, diff, inverse, reference semantics and `✅️applies` / `⛔️refuses` tests.
The fixture vectors are not written (`SEMIO_ENERGY_WRITE_FIXTURES=1`). They need `ShwSystemConfig` with the six new
fields (`hvac-inputs-shw.md`), and the same six fields on:

- `ShwSystemConfigPatch` (`S/🧬️schema/🔺️diff/🧱️entities`)
- `StateShwSystemConfig` (`📸️snapshot/🧳️state`; `source` as `SealedShared<HeatSourceKind>`), `state_patch!`, field keys, SQLite

To mount: module blocks and `pub use` in `A/🚿️shw-system/🦀️.rs`; variants in `A/🦀️.rs`; test modules in
`A/🧪️tests/🔬️shw-system`; TypeScript interfaces (`A/🚿️shw-system/🟦️.ts`, `A/🟦️.ts`); `A/{🔣️.json,🛰️.proto,🔗️.graphql}`;
both text grammars and the binary protocol under `S/🚪️io`; the kind registries (`S/🔮️oracles/🔣️.json`,
`S/🧪️tests/🏛️mutate-energy-model-1`, `A/🧪️tests/🔬️fixtures`).

With them:

- `create-shw-system`: payload, schema, birth recipe (numbers `fixed`, `source` `sealed-copy`), diff (refuse
  `row.refusal()`), inverse, and the `delete` inverse carry the six fields.
- `change-shw-system-setpoint`: bounds become exclusive (0, 100) and it refuses a setpoint at or below mains temperature.
  The native producer checks schema bounds only.
- Catalogue `shw_systems.create`: add `"source": "Electricity", "efficiency": 1`.

## Schemas: 17 leaves

Each has `🧬️schema/🔣️.json` (EN/DE form labels, operation recipe) and a descriptor `🔣️.json`. Generator:
`python3 🐍️generate-hvac-mutation-leaves.py` from the repository root; it overwrites these leaves.

| Ledger | binaryTag | proto | kinds |
| --- | --- | --- | --- |
| 544 | 340 | 970 | `replace-zone-equipment-design` |
| 627-630 | 341-344 | 971-974 | `create-`, `delete-`, `rename-plant-equipment`, `replace-plant-equipment-design` |
| 631-634 | 345-348 | 975-978 | `set-`, `clear-loop-pump`, `set-`, `clear-plant-connection` |
| 635-637 | 349-351 | 979-981 | `create-`, `delete-`, `replace-air-system-design` |
| 752-756 | 352-356 | 982-986 | SHW: the 3 above, `change-…-mains-temperature` (353), `replace-shw-system-heater` (356) |

Folders: `A/{🔧️zone-equipment,⛽️plant-equipment,💦️loop-pump,🪢️plant-connection,🪭️air-system-design,🚿️shw-system}`.
The schemas were not validated against a JSON Schema or derive tool. Do not register the 14 schema-only kinds in the
aggregate before the gaps below are closed. Doors use tags 320-328 and proto 950-958, so there is no clash.

## Reference checks: `E/🔋️model/🔗️hvac-references`

- Refusals with EN/DE texts: `zone_equipment_design_refusal` (label fit), `ShwSystemConfig::refusal`,
  `PlantEquipment::{refusal,serves}`, `LoopPump::refusal`, `PlantConnection::refusal`, `PlantLoopConfig::refusal`,
  `Model::hvac_refusals`.
- Queries: `loops_listing`, `units_connected_to`, `hvac_schedule_holders`, `air_designs_broken_by`, `air_design_refusal`.
- Test and fixture: 36 cases, 11 admitted, written by `python3 -I 🐍️hvac-references-oracle.py`. The air design queries
  have no cases.
- Mount (needs `design`, the SHW fields, plant collections and `air_system_designs`):
  in `E/🔋️model/🦀️.rs` `#[path = "🔗️hvac-references/🦀️.rs"] mod hvac_references; pub use hvac_references::*;`; in
  `Model::validate` push `Error::severe(format!("{code}: {}", id.0))` for each of `self.hvac_refusals()`, and
  `require_schedule` for `air_system_designs[].availability_schedule_id`.
- `ShwSystemConfig::refusal` duplicates `ShwTank::refusal`; keep one.

## What the native mutation derive lacks (`A/✨️derive`, `EnergyNativeMutation`)

Read from part of its source, not tried.

| Need | Leaves |
| --- | --- |
| Upsert and clear of a row keyed by a foreign id (`set-row`, `clear-row`) | pump, connection |
| Replace of many flat payload fields composing a nested enum or struct (`replace-row`; `facet-row` covers a fixed list of transforms only) | zone design, plant design, air design, heater |
| Row birth of nested values from flat inputs (`create-row`) | plant equipment, air design, extended `create-zone-equipment` |
| A scalar rule comparing two fields (mains below setpoint) | mains temperature |

## 4 collections without state rows or SQLite

`plant_equipment`, `loop_pumps`, `plant_connections`, `air_system_designs`. Each lacks state rows, diff patches,
snapshot reads, field keys, SQLite tables, retained input, the snapshot/diff schemas, and catalogue arms and family
rows. Their delete and name leaves wait on the same rows. `design` on zone equipment is missing from the same places.

## Two fixtures that contradict the new rules

1. `E/🔋️model/🧬️model-aggregate-and-fixtures/🦀️.rs` line 372: heating loop 60 lists equipment 61, which does not exist
   (`plant-loop-equipment`). Give it a boiler and a pump.
2. `A/🔧️zone-equipment/🔧️change-type/🧪️tests/✅️swaps`: changes unit 13 to `FanCoil` while its design is the default
   baseboard (`zone-equipment-design-label`). Section 2.1 of the step list wants this refused; `change-type` does not
   check it yet.

Also `E/🌰️kernel/🧪️tests/🔬️unit/🦀️.rs` line 38 builds a `FanCoil` row, which needs a forced-air design. Other
fixtures and assets were not searched systematically.

## Missing library sources

No library entry was added for hot water, plant equipment, pumps or air systems: no cited source for their values was
identified, and the repository was not searched exhaustively. The plant fixture curves are test inputs, not defaults.

## Ledger entries not recorded

`📓️mutation-tag-ledger.md` has none of the 17 rows above (ledger 544, 627-637, 752-756; tags 340-356; proto 970-986).
Record them before registering any leaf.

## Not covered

Airflow, refrigeration, water use and faults.
