# One snapshot schema change: doors and HVAC inputs (ordered steps)

2026-12-23. From source reading and the input files; nothing edited, built or run. Owner: energy-editor.
`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`, `M` = `E/🔋️model`.

`schema-change-design.md` (**SCD**) is the base: doors = SCD section a (not repeated), HVAC shapes = SCD section b,
file list = SCD "Artifact files to change". This file adds fields, numbers, order and the differences (end).

## 0. State found

- Mounted in `M`: `HeatSourceKind`, `ZoneEquipmentDesign` (+`Tag`, `parts()`), flags still `[bool; 2]`, no `design` field.
- Present but **not mounted**: `M/💧️plant-entities`, `M/🌬️air-system-design`.
- Rows 5 and 7 (`wave-a.md`) change ledger bytes and kernel state only: **no model schema change**.

## 1. Numbers and tags

Two separate namespaces:

| Namespace | Where | Rule |
| --- | --- | --- |
| Ledger number (proto `oneof` field, sort order) | `📓️mutation-tag-ledger.md`, `🛰️.proto` | by range; 313 is `add-construction-layer` |
| Descriptor `binaryTag` | each leaf `🔣️.json` | 310 leaves, max 312, unique; next free **313** |

Record the rows below in the ledger first. `binaryTag`s: 313 to 359, in table order. Retired leaves leave gaps
(2, 3, 4 are already gaps). The ledger still says `binaryTag` is null; the leaves disagree. Check how a removed
variant affects ordinal and tag assertions on the first retirement.

| Ledger | Leaf |
| --- | --- |
| 13–23 | `create-airflow-network`, `delete-airflow-network`, `change-airflow-wind-speed-ratio`, `add-airflow-zone`, `remove-airflow-zone`, `create-airflow-path`, `delete-airflow-path`, `replace-airflow-path-component`, `change-airflow-path-elevation`, `change-airflow-path-neighbour`, `change-airflow-path-schedule` |
| 237–245 | `create-door`, `delete-door`, `rename-door`, `change-door-surface`, `change-door-construction`, `change-door-area`, `change-door-height`, `change-door-sill-height`, `replace-door-vertices` |
| 544 | `replace-zone-equipment-design` |
| 627–630 | `create-plant-equipment`, `delete-plant-equipment`, `rename-plant-equipment`, `replace-plant-equipment-design` |
| 631–634 | `set-loop-pump`, `clear-loop-pump`, `set-plant-connection`, `clear-plant-connection` |
| 635–637 | `create-air-system-design`, `delete-air-system-design`, `replace-air-system-design` |
| 752–756 | `change-shw-system-loss-coefficient`, `-mains-temperature`, `-ambient-temperature`, `-peak-draw`, `replace-shw-system-heater` |
| 757–762 | `change-refrigeration-system-load-schedule`, `-evaporating-temperature`, `-compressor-count`, `-defrost-power`, `replace-refrigeration-system-compressor`, `-condenser` |
| 763–764 | `change-water-system-pumping-head`, `-pump-efficiency` |
| 765–766 | `replace-fault-parameters`, `change-fault-availability-schedule` |

Retire: 6 `replace-airflow-network`, 738 `change-refrigeration-system-case-count`, 743 `change-water-system-fixture-count`,
749 `change-fault-type`, 751 `change-fault-start-schedule`. Do not reuse the numbers.
Keep: `change-refrigeration-system-design-load`, `-defrost-schedule`, `change-fault-target-equipment`, `change-fault-severity`,
`change-shw-system-{heater-capacity,storage-volume,setpoint,schedule}`.
Extended payloads (same number): `create-zone-equipment`, `-shw-system`, `-refrigeration-system`, `-water-system`, `-fault`
(and their `delete` inverses). Payloads carry the flat fields; no defaults.

## 2. Entities and fields

No field has a default except where the table says so. Numbers are finite `f64`; collections default empty, `Option` to `None`.
All new ids are unique in their collection. Refusal codes in brackets; full texts en/de are in the input files.

### 2.1 `ZoneEquipmentAssignment.design: ZoneEquipmentDesign`

Default for existing rows: `Baseboard { Electricity, 1.0 }`.

| Variant.field | Type, unit | Validation |
| --- | --- | --- |
| both `.source` | `HeatSourceKind` | Baseboard: not HeatPump |
| both `.efficiency` | - | electricity, gas (0, 1]; heat pump COP >= 1; 0 with Electricity if no heating section |
| ForcedAir `.heating`, `.cooling`, **`.continuous_fan`** (new) | bool; fan flag default false | baseboard: all false |
| `.cooling_cop`, `.sensible_heat_ratio` | -, - | with cooling: > 0, (0, 1]; else 0 |
| `.fan_flow_m3_s`, `.fan_efficiency` | m³/s, - | > 0, (0, 1] |
| `.fan_pressure_pa`, `.outdoor_air_m3_s` | Pa, m³/s | >= 0; outdoor air <= fan flow |

Label fit (decision here): Baseboard, Radiant, Erv take `Baseboard`; FanCoil, Ptac, VrfTerminal, UnitHeater,
WaterToAirHp take `ForcedAir`. Refused in `create`, `change-type`, `replace-zone-equipment-design` (one fixture each).
Fixtures and importers write the fitting variant, so the baseboard default applies to fitting labels only.
`heating_capacity_w`, `cooling_capacity_w` stay the coil capacities.

### 2.2 `ShwSystemConfig` (additions)

| Field | Type, unit | Validation (`shw-…`) |
| --- | --- | --- |
| `ua_w_per_k` | W/K | >= 0 (`loss-coefficient`) |
| `source`, `efficiency` | `HeatSourceKind`, - | (0, 1]; heat pump >= 1 (`efficiency`, `cop`) |
| `mains_temperature_c` | °C | [0, setpoint) (`mains-temperature`) |
| `ambient_temperature_c` | °C | finite (`ambient-temperature`) |
| `peak_draw_l_s` | l/s | >= 0 (`peak-draw`) |

Existing fields now validated: volume > 0, capacity > 0, setpoint (0, 100), schedule exists.

### 2.3 Plant: `plant_equipment`, `loop_pumps`, `plant_connections` (types exist in `M/💧️plant-entities`)

| Field | Type, unit | Validation |
| --- | --- | --- |
| `PlantEquipment { id, name, design }` | `Boiler`, `Chiller`, `HeatPump` | listed by `PlantLoopConfig.equipment_ids` in dispatch order |
| Boiler `fuel`, `nominal_capacity_w`, `nominal_efficiency` | enum, W, - | > 0; (0, 1.1] |
| Boiler `min_part_load_ratio`, `efficiency_curve[4]` | - | [0, 1]; not all zero |
| rating `reference_capacity_w`, `reference_cop` | W, W/W | > 0 |
| rating `capacity_curve[6]`, `eir_temperature_curve[6]`, `eir_part_load_curve[3]` | - | not all zero |
| rating `min_part_load_ratio`, `min_unload_ratio` | - | [0, 1], first <= second |
| rating `source_temperature_min_c`, `_max_c` | °C | min < max |
| `LoopPump { loop_id, head_pa, total_efficiency, part_load_curve[4] }` | id, Pa, -, - | one per loop; > 0; [0.1, 1]; not all zero |
| `PlantConnection { equipment_id, heating_loop_id?, cooling_loop_id? }` | ids | one per unit; unit and loops exist, loop type matches, not both empty |
| `PlantLoopConfig` (existing) | °C, kg/s | flow > 0; heating supply > return, cooling supply < return |

### 2.4 `air_system_designs: Vec<AirSystemDesign>` (types and `validate(&Model)` exist in `M/🌬️air-system-design`)

| Field | Type, unit | Validation (`air-design-…`) |
| --- | --- | --- |
| `id`, `air_loop_id` | ids | one design per loop (`loop`) |
| `availability_schedule_id`, `setpoint_manager_id` | ids | exist; `Scheduled` manager has a schedule (`setpoint-manager`) |
| `minimum_` / `maximum_supply_temperature_c` | °C | min <= max (`temperature-limits`) |
| `fan_pressure_pa`, `fan_efficiency` | Pa, - | >= 0; (0, 1] (`fan`) |
| `heating?`, `terminals[].reheat?` `{source, efficiency, capacity_w}` | -, -, W | capacity > 0; efficiency as 2.1 (`coil`) |
| `cooling?` `{capacity_w, cop, sensible_heat_ratio}` | W, -, - | > 0; ratio <= 1 (`coil`) |
| `economizer?` | `DifferentialDryBulb`, `DifferentialEnthalpy`, `FixedDryBulb{lockout_c °C}` | present exactly when `economizer_enabled` |
| `heat_recovery_effectiveness?` | - | (0, 0.95], needs outdoor air system |
| `terminals[] {zone_id, supply_flow_m3_s, reheat?}` | id, m³/s | exactly the loop zones, > 0; sum of flow × multiplier = loop flow |

Outdoor air system of the loop: at most one, `0 <= min_oa <= supply`.

### 2.5 `airflow_network: Option<AirflowNetworkDefinition>` (replaces `zone_node_ids`, `outdoor_node_id`, `link_ids`)

| Field | Type, unit | Validation (`airflow-…`) |
| --- | --- | --- |
| `zone_ids` | `Vec<EntityId>` | non-empty, unique, exist |
| `wind_speed_ratio` | - | (0, 2] |
| `paths[] {id, zone_id, neighbour, elevation_m, component, schedule_id?}` | ids, m | zone in network, neighbour differs; finite |
| `AirflowNeighbour` | `Zone(id)` or `Outdoors{wind_pressure_coefficients}` | 1..36 values in [-2, 2] |
| `AirflowComponent::Crack {flow_coefficient_kg_s, flow_exponent}` | kg/s at 1 Pa, - | > 0; [0.5, 1] |
| `AirflowComponent::Opening {discharge_coefficient, width_m, height_m}` | -, m, m | (0, 1]; > 0 |
| `schedule_id` | open fraction | openings only, exists |

Every zone reaches outdoors (`isolated-zone`). Path, neighbour and component type names are chosen here.

### 2.6 `RefrigerationConfig` (keep the repo name): remove `case_count`

| Field | Type, unit | Validation (`refrigeration-…`) |
| --- | --- | --- |
| `design_load_w` (kept) | W | >= 0 |
| `load_schedule_id` (new), `defrost_schedule_id` (now defrost only) | fraction | exist |
| `evaporating_temperature_c` | °C | below lowest condensing |
| `compressor_count` | u32 | > 0 |
| `capacity_coefficients`, `power_coefficients` | `[f64; 10]` AHRI 540, W | positive at operating point |
| `condenser_rated_rejection_w`, `condenser_rated_temperature_difference_k` | W, K | > 0 |
| `condenser_fan_power_w`, `defrost_power_w` | W | >= 0 (defrost 0 = off cycle) |
| `minimum_` / `maximum_condensing_temperature_c` | °C | min < max |

### 2.7 `WaterSystemConfig`: remove `fixture_count`

`peak_flow_l_s` l/s >= 0 (kept); `schedule_id` fraction 0..1 (kept); new `pumping_head_pa` Pa >= 0 (0 = mains);
new `pump_efficiency` (0, 1].

### 2.8 `FaultDefinition`

`id`, `target_equipment_id` (kept); `severity` [0, 1]; `availability_schedule_id` (renames `start_schedule_id`);
`parameters: FaultParameters` (replaces `fault_type`; delete `FaultType`). Two faults of one kind on one target refuse.

| Variant | Fields | Target |
| --- | --- | --- |
| `ThermostatOffset` | `offset_k` K, abs <= 20 | thermostat |
| `BoilerDegradation` | `efficiency_factor` (0, 1] | boiler in `plant_equipment` |
| `ChillerFouling` | `capacity_factor`, `cop_factor` (0, 1] | chiller in `plant_equipment` |
| `DamperStuck` | `stuck: DamperPosition` = `Closed`, `Open`, `Leaking{leakage_fraction (0, 1]}` | outdoor air system |
| `CoilFouling` | none | any (ignored, finding) |

Cascades and referential refusals: SCD section b, last two paragraphs.

## 3. Ordered steps (artifact owner)

Test first at each step. Command: `repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p <crate> --jobs 4`.
Batch edits so the shared worktree keeps building.

1. Ledger rows (section 1); tell kernel and editor agents the freeze starts.
2. Model crate, one batch: `continuous_fan` (`[bool; 3]`, per `hvac-zone-unit-rules.md`), `design` field, `Door`, mount plant and
   air files, fields 2.2 to 2.8, new airflow types, `require_schedule` loops, refusals. Test crate `-model`.
   **Same batch:** every consumer that no longer compiles (literals; kernel airflow stage; precompute faults;
   refrigeration and water use of removed fields; `zone_hvac` `continuous_fan`). Removed or reshaped fields force
   the matching kernel mount (section 4, items 4 to 6) to land here.
3. Schemas, schema first: snapshot then diff (JSON, TypeScript, proto, GraphQL), then Rust state, read, diff, field
   keys, structure, genesis, carrier, pack, bridge, descriptor, binary and text codecs.
4. SQLite (`🗄️.sql`, `📏️cells`, `⚙️systems`, row codec; tables per SCD) and `🧵️simulation-session/🧮️retained-input`.
5. Fixtures and `🖼️assets/*/🗣️.dsl.semio` by hand; run snapshot, diff, SQLite and fixture tests. Give the demo loop
   (`EntityId(61)`) real equipment and a pump.
6. Mutations group by group, each with `applies`, `refuses`, `no-op`, en/de, inverse: zone equipment, door, SHW,
   water, refrigeration, fault (needs plant), plant, air, airflow. Update `🐍️generate-mutation-leaves.py`,
   aggregate, catalogue, grammar, protocol, oracle, feature file (ledger section 4). Run diff and mutation tests.
7. Remaining mount (section 4), then `-sim`, `-results`, `-kernel`.
8. io: epJSON, IDF, gbXML, semio model, mesh, IFC (SCD table and gbXML section); then EnergyPlus 25.2 comparisons.
9. Editor catalogue, inspector, multi-edit, 3D view, en/de labels.

## 4. Engine mount order

Mount lines are in the named input file.

1. Zone units: `hvac-zone-unit-rules.md`, then build `ZoneEquipment` from `design` (`hvac-wiring.md` step 6).
2. Plant (`hvac-inputs-plant.md`); baseboard connections work at once, coil connections need item 1.
3. SHW (`hvac-inputs-shw.md`); then delete the old water heater types.
4. Refrigeration and water incl. water volume ledger (`hvac-inputs-other.md`).
5. Airflow (same file); delete old `AirflowNetwork`, `AfNode`, `AfLink`.
6. Faults (same file); needs plant and air for boiler, chiller, damper targets: thermostat first, rest after 2 and 7.
7. Air loops (`hvac-inputs-air.md`).
8. Doors and interzone openings (SCD section a).
9. Rows 7 then 5 (`wave-a.md`), independent of the schema.

`DeliveredEnergy`, `facility_purchases`, the coverage `DECLARATION` and ledger `affected_end_uses` are edited by
items 2 to 7: one owner, one item at a time (purchase array length grows cumulatively).

## Conflicts and differences

| Topic | Sources | Resolution |
| --- | --- | --- |
| Next tag 313 | `hvac-wiring` vs ledger | two namespaces (section 1); new leaf is ledger 544, `binaryTag` from 313 |
| `ledger number` for new leaves | SHW, other: "next free" | allocated once in section 1, no overlap |
| `RefrigerationSystemConfig` | other, SCD vs repo | repo name `RefrigerationConfig` |
| `change-refrigeration-*`, `replace-refrigeration-*` | other, SCD vs existing leaves | `-refrigeration-system-` |
| `change-fault-target` | other, SCD | existing `change-fault-target-equipment` |
| `create-/delete-*` as "new" for refrigeration, water, fault | other | they exist; extend |
| `plant-equipment/create` style | plant vs SCD | SCD slugs `create-plant-equipment` |
| `add-plant-loop-equipment` 607/608 "speculative" | ledger section 6 | stale: it is 620/621 and gets a backing collection; refuse unknown or wrong kind |
| `design` flags | wiring (2) vs unit rules (3) | 3 |
| Baseboard default for all rows vs label-fit refusal | wiring steps 2 and 7 | label table in 2.1 |
| `ZoneEquipmentDesign` as "step 1" | wiring | already done |

**Differences from SCD** (otherwise agreed): names in the table above; SCD orders kernel mounting after mutations,
but step 2 must include the consumers of removed or reshaped fields; SCD omits units, ranges and the label fit
(sections 2.1 to 2.8 here).

**Pre-existing defect:** `🛰️.proto` `oneof` uses 924–932 twice (site/ground/run leaves and glazing/PV leaves), which
`protoc` rejects. Renumber one set and add it to the ledger (its ranges stop at 923) before step 6.
