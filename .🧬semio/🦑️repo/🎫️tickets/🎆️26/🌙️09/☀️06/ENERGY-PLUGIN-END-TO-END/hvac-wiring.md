# HVAC wiring

## Honoured-content declaration (ready to use)

| What | Where |
| --- | --- |
| Declaration `DECLARATION: &[CollectionCoverage]` | `semio_s_plugin_energy_engine_kernel::coverage`, file `E/🌰️kernel/🧾️coverage/🦀️.rs` |
| `coverage_findings(&Model) -> Vec<CoverageFinding { code, collection, level, entities }>` | same; pure, usable by the editor before a run |
| `coverage_text(code, "en" or "de")` | same; no default language |
| `Results.diagnostics` | one `Warning` per finding: `message` = code, `context` = comma-separated entity names (set in `🧪️sim/🔍️pipeline`) |

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`.

For the results owner: the encoded run output (commit census and writer in `🧪️sim`) does not carry `Results.diagnostics`, so a window that reads the encoded output must call `coverage_findings` itself or the encoder must add them.

## Status: written, not compiled, no test run, no EnergyPlus run

Coordinator build pause. Checked without building: `rustfmt` parses the edited files; scripts compare declaration, fixtures and structs.

| System | State in source |
| --- | --- |
| Ideal loads | wired; supply temperature limits and outdoor air reported as ignored |
| Mechanical ventilation | wired including fan electricity `V * schedule * dp / efficiency` in `delivered.fan_w` (exhaust fan, no heat to the zone) |
| PV | wired |
| Electric baseboard | wired (efficiency 1); gas booking removed |
| Other zone equipment | partly: radiant, PTAC, VRF, ERV, unit heater, water-to-air still act as electric baseboard; fan coil delivers nothing (its placeholder fan was removed) |
| Forced-air unit physics (`ZoneEquipment::ForcedAir`) | implemented and fixture-tested only; the model has no parameters for it, so no run uses it |
| Plant, hot water, refrigeration, water, airflow network, battery, faults | partly (placeholders) |
| Air loops, outdoor air, setpoint managers, load centres, solar thermal, sizing objects, room air | ignored |
| Output variables | marked honoured by another agent during this work; not verified here |

Fixed by reading, not yet observed failing: electric coils reported consumption as `gas_consumption_w`; they now report `electric_power_w`. The electric baseboard therefore added its heat to `gas_w` as well as to `heating_w`.

For the results owner: `DeliveredEnergy.total_electric_w` counts thermal `heating_w` and `cooling_w` as electricity. Gas or heat-pump heating cannot be booked correctly until delivered heat and purchased energy are separate.

## Purchased energy (booked through `Ledger::book`)

| Purchase | Carrier, end use | Booked in |
| --- | --- | --- |
| Electric baseboard (and future heat pump heating) | Electricity, Heating | `record_zone_hour`, times zone multiplier |
| Gas heater (no model parameter yet) | NaturalGas, Heating | same |
| DX cooling (no model parameter yet) | Electricity, Cooling | same |
| Lighting, plug loads, ventilation and unit fans | Electricity, InteriorLighting / InteriorEquipment / Fans | `record_zone_hour`, times zone multiplier |
| Plant pump and water-use placeholder | Electricity, Pumps | `step_ledger_hour`, `facility_purchases` |
| Hot water placeholder | Electricity, WaterSystems | same |
| Refrigeration placeholder | Electricity, Refrigeration | same |
| Ideal loads | IdealHeating, IdealCooling (loads, never fuels), less what zone equipment delivered | `record_zone` |

`DeliveredEnergy` separates heat (`heating_w`, `cooling_w`, and the `equipment_` part) from purchases.
`ZoneState::purchases` (lighting, plug loads, fans, equipment fuels) and `DeliveredEnergy::facility_purchases`
are the only lists of what was bought: the pipeline books them and the electrical balance sums them.

## Electrical balance

Stage order per hour: zone commit, plant, hot water, refrigeration, water, PV, then the balance. Load is the
Electricity entries of both lists (zones times multiplier) minus the PV generation that is booked. Batteries
are served in list order against what is left, using `electrical::Battery` (round-trip efficiency split evenly,
state of charge 0 to 1, each starting at 0.5 because the model has no initial or minimum charge). The result is
in `battery_charge_w`, `battery_discharge_w`, `grid_import_w`, `grid_export_w`; none of it enters the load.
`battery_storage` is now `Honoured`. The placeholder transformer is gone; `electrical_load_centers` stay ignored.

For the results owner: in your ledger `ZoneHour::equipment_electricity_w` became `equipment_heating_w` and
`equipment_cooling_w` (heat, subtracted from the ideal loads), `record_zone` no longer books it, `EndUse` is
re-exported. `ZoneHour` also lost `lighting_w`, `equipment_w` and `fan_w`: everything bought arrives through
`book`. Your ledger test and report test now book it themselves (fixture key `equipmentHeatShare`, expected
figures unchanged). Grid import and export are not in the ledger yet; purchased electricity there is building
consumption, not net import. The older `Results.meters` table still meters delivered heat of non-ideal zones as electricity.

## Zone equipment parameters: step list (not started)

Every step ends with a workspace build of the named crates before the next one starts. Binary tags 309 to 312
belong to the glazing and gas mutations; the next free tag is 313. Hand-written native membership receivers
implement `references()` (renamed from `reference()`). `A` = the energy model artifact's `✳️any` folder.

1. Model crate (`semio-s-plugin-energy-engine-model`): add `HeatSourceKind { Electricity, NaturalGas, HeatPump }`
   and `ZoneEquipmentDesign`, a `Copy` enum `Baseboard { source, efficiency }` / `ForcedAir { heating: present,
   source, efficiency, cooling: present, cooling_cop, sensible_heat_ratio, fan_flow_m3_s, fan_pressure_pa,
   fan_efficiency, outdoor_air_m3_s }`, derived like `SetpointManagerKind`, with `parts()` / `from_parts()`
   (tag plus flat fields, unused fields zero) and unit tests for the round trip. Nothing uses it yet.
2. Add the field `design` to `ZoneEquipmentAssignment` and every place that builds or copies the row, in one
   step, all rows `Baseboard { Electricity, 1.0 }`: engine tests and fixtures; `A/🧬️schema/📸️snapshot/🧳️state`
   (row, read, diff, field key); `A/🧬️schema/🔺️diff/🧱️entities`; `A/🧵️simulation-session/🧮️retained-input`;
   sqlite (`🗄️.sql`, `📏️cells`, `⚙️systems`); the `create` mutation's diff and inverse (no payload change:
   the diff sets the default); epJSON import. Build snapshot, diff, mut-zone-equipment, mutations, sim.
3. Schemas of the new field: JSON, TypeScript, proto and GraphQL for snapshot and diff, the Python generator
   `🐍️generate-mutation-leaves.py`, and snapshot fixtures with a non-empty `zoneEquipment`. Run the schema and
   fixture tests.
4. New leaf `replace-zone-equipment-design` (tag 313) on the `replace-setpoint-manager-kind` pattern: payload,
   diff, inverse, reference, descriptor, payload schema, grammar, protocol, aggregate enum, catalogue, both
   languages, fixtures `applies`, `refuses` (bad efficiency, ratio, unused field not zero) and `no-op`. Delete
   of a zone and `delete-zone-equipment` inverses must restore `design`. Tell the authoring agent before this
   step: it adds editor controls.
5. Extend `create-zone-equipment` with the same flat fields; regenerate its schema and fixtures.
6. Kernel: build the engine `ZoneEquipment` from `design` in the zone equipment stage (test first: the
   forced-air fixtures run through a model). Set coverage rows and findings for fan coil, PTAC, VRF, unit heater.
7. `equipment_type` stays the catalogue label and `heating_capacity_w` / `cooling_capacity_w` stay the coil
   capacities; refuse a `design` kind that does not fit the label in `create`, `change-type` and
   `replace-zone-equipment-design`, and add one refusal fixture to each.
8. epJSON and IDF export and import of the parameters, then the EnergyPlus 25.2 comparison.

## Exact next step

Coordinator runs the tests of the editor artifact (report test), `-coils`, `-zone-hvac`, `-results`, `-kernel`, `-sim`; fix what fails. Then step 1.

```
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p <crate> --jobs 4
```

## Changed files

- `E/🌰️kernel/🧾️coverage/` (new: module, unit tests, JSON fixture)
- `E/🌰️kernel/🦀️.rs`, `⚙️config-and-state`, `🧰️kernel-helpers`, `🧮️zone-balance`, `🏭️commit-and-secondary-systems`,
  `🧭️zone-preparation`, `📋️timestep-job-types`, `🧪️tests/🔬️unit`
- `E/🌡️zone_hvac/🦀️.rs`, its unit tests, new `🧪️tests/🧫️fixtures/`
- `E/🌀️coils/🦀️.rs` and unit tests; `E/🌬️air_system/🦀️.rs`, `E/🔚️terminal/🦀️.rs` (new field only)
- `E/🧪️sim/🔍️pipeline/🦀️.rs` (diagnostics, facility and zone booking)
- `E/🧾️results/📒️ledger/🦀️.rs`, its test and fixture (described above)

`zone_hvac`'s Cargo manifest still lists the unused coils, fans and heat-recovery dependencies.
