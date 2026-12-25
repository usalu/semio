# Central plant: inputs, loop step, wiring

Status: new unmounted files only. Not compiled (no cargo/repo builds), Rust tests never run. `rustfmt` parses both Rust files; the oracle ran and wrote the fixture. No EnergyPlus comparison. The fixture curve coefficients are test inputs, not defaults.

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`

| File | Content |
| --- | --- |
| `E/🔋️model/💧️plant-entities/🦀️.rs` | input types |
| `E/🌰️kernel/💧️hydronic-plant/🦀️.rs` | loop step, coil connection, purchases, coverage rows, findings, en/de texts |
| `E/🌰️kernel/💧️hydronic-plant/🧪️tests/{🔬️unit,🧫️fixtures}` | tests and JSON fixture |
| `🐍️hvac-plant-oracle.py` (ticket) | independent oracle, `python3 -I`, rewrites the fixture |

## Schema

All numbers finite `f64`, ids `u32`. Every field is required; there are no defaults. Curves: biquadratic `c0 + c1 x + c2 x² + c3 y + c4 y² + c5 x y` (x leaving load water °C, y entering source air °C), quadratic/cubic in ascending order.

| Type | Field | Type / unit | Validation |
| --- | --- | --- | --- |
| `PlantEquipment` | `id`, `name`, `design` | id, string, enum | referenced by `PlantLoopConfig.equipment_ids` in dispatch order |
| `design.Boiler` | `fuel` | `NaturalGas`\|`Electricity`\|`OtherFuel` | |
| | `nominal_capacity_w` | W | > 0 |
| | `nominal_efficiency` | - | (0, 1.1] |
| | `min_part_load_ratio` | - | [0, 1] |
| | `efficiency_curve` | [4] cubic in PLR | not all zero |
| `design.Chiller.rating`, `design.HeatPump.rating` | `reference_capacity_w` | W | > 0 |
| | `reference_cop` | W/W, includes condenser/source fans | > 0 |
| | `capacity_curve`, `eir_temperature_curve` | [6] biquadratic | not all zero |
| | `eir_part_load_curve` | [3] quadratic in PLR | not all zero |
| | `min_part_load_ratio`, `min_unload_ratio` | - | [0, 1], min PLR ≤ unload |
| | `source_temperature_min_c`, `_max_c` | °C | min < max |
| `LoopPump` | `loop_id` | id | one per loop (first wins) |
| | `head_pa` | Pa | > 0 |
| | `total_efficiency` | - (motor × impeller) | [0.1, 1] |
| | `part_load_curve` | [4] cubic, power fraction over flow ratio | not all zero |
| `PlantConnection` | `equipment_id` | zone equipment id | must exist |
| | `heating_loop_id`, `cooling_loop_id` | optional id | loop of type Heating / Cooling |
| `PlantLoopConfig` (existing) | temperatures, `design_flow_kg_s` | °C, kg/s | flow > 0; Heating supply > return, Cooling supply < return |

Boilers and heat pumps serve Heating loops, chillers Cooling loops. Condenser loops are not supported (chillers are air cooled). A loop with any missing or inadmissible part delivers nothing and is reported; connected coils then get zero capacity, never a silent fallback.

## Physics (EnergyPlus Engineering Reference)

- "Plant/Condenser Loop Load Distribution", sequential: units load in `equipment_ids` order up to available capacity.
- "Boilers": fuel = load / (nominal efficiency × curve(max(PLR, min PLR))). No parasitic power, no water-temperature dependence.
- "Electric Chiller Model Based on Condenser Entering Temperature" and "Electric Input to Output Ratio (EIR) Plant Loop Heat Pumps": available = ref × CapFT; power = available / COP × EIRFT × EIRFPLR(max(PLR, unload)) × cycling. No defrost, no heat recovery.
- "Pumps", variable speed: design power = flow/998 × head / efficiency (reuses `plant::Pump`), times the cubic. No minimum flow, no pump heat to the water.
- Loop capacity is also limited to design flow × cp × design ΔT.

Simplifications: hourly mean loads; coil capacity independent of water temperature; zones draw loop capacity first come, first served; cp from `props::water_cp_j_per_kg_k` (within 0.7 % of tables).

## Reuse check of `🏭️plant` / `📉️curves`

Reused: `Pump`, `PerformanceCurve`. Not reused, defective:

- `Boiler::simulate`: hard-coded 50 W and 200 W electricity, efficiency clamped to [0.5, 1].
- `ChillerEir::simulate`: `reference_cop` only caps COP; the curve is taken as absolute EIR; no capacity curve.
- `HeatPump::simulate`: hard-coded 3 %/K temperature factor, COP floor 1.5.
- `PlantLoopSimulation`: computes and discards density.
- Current kernel stage: fixed pump, 100 kW per unit.

`Pump::simulate` applies its curve to head, not power, hence the constant curve plus explicit power cubic.

## Mount lines

`E/🔋️model/🦀️.rs`, after `pub use hvac_entities::*;`:

```rust
#[path = "💧️plant-entities/🦀️.rs"]
mod plant_entities;
pub use plant_entities::*;
```

`E/🔋️model/🧬️model-aggregate-and-fixtures/🦀️.rs`, in `struct Model` after `plant_loops` (plus every literal construction, and id-uniqueness validation next to `zone_equipment`):

```rust
    pub plant_equipment: Vec<PlantEquipment>,
    pub loop_pumps: Vec<LoopPump>,
    pub plant_connections: Vec<PlantConnection>,
```

`E/🌰️kernel/🦀️.rs`, next to `pub mod coverage;` (no Cargo change):

```rust
#[path = "💧️hydronic-plant/🦀️.rs"]
pub mod hydronic_plant;
```

Then drop `use crate::plant::{PlantLoopSimulation, PlantStream, Pump};` there.

`E/🌰️kernel/🧾️coverage/🦀️.rs`:

- Replace the `plant_loops` row of `DECLARATION` with the four rows of `PLANT_DECLARATION`.
- Delete the `"plant-loop"` text and `out.add("plant-loop", …)`; add `out.findings.extend(crate::hydronic_plant::plant_findings(&model.plant_loops, &model.plant_equipment, &model.loop_pumps, &model.plant_connections, &model.zone_equipment));`.
- In `coverage_text`, fall back to `crate::hydronic_plant::plant_text(code, language)` when the code is not in `COVERAGE_TEXTS`.
- Update the `plant-loop` entry of the coverage fixture.

`E/🧾️results/📒️ledger/🦀️.rs`, `affected_end_uses`: replace `"plant-loop" | "water" => &[Pumps]` with `"water" => &[Pumps]` and add `"plant-loop-simplified" | "plant-loop-condenser" | "plant-loop-inoperable" | "plant-equipment-unused" | "plant-connection-invalid" => &[Heating, Cooling, Pumps],`.

## Kernel wiring

1. `⚙️config-and-state`: `DeliveredEnergy` gains `plant_heating_electric_w`, `plant_cooling_electric_w`, `plant_gas_w`, `plant_other_fuel_w` (also in `scaled`). `facility_purchases` adds `(Electricity, Heating)`, `(Electricity, Cooling)`, `(NaturalGas, Heating)`, `(OtherFuel, Heating)`. The pipeline then books them through `Ledger::book` and the electrical balance counts them, so `LoopOutput::purchases` must not be booked a second time. `SimulationModel` gains `loop_loads: LoopLoads`, set to `LoopLoads::new(model.plant_loops.len())` at the start of each hour.
2. `🧮️zone-balance`, `ZoneEquipment` stage: find the `PlantConnection` of the assignment; per connected side `available = loop_loads.remaining_w(i, plant.capacity_w(outdoor)) / multiplier` (`Some(0.0)` if `LoopPlant::resolve` is `None`); `let unit = connect(unit, heat, cool);` simulate; `let (h, c) = draw(&unit, &mut output, heat.is_some(), cool.is_some());` before the purchases are accumulated; `loop_loads.add(i, h or c × multiplier)`.
3. `🧮️zone-balance`, `Clear` stage, before `self.substep_cursor += 1`: `state.loop_loads.close_step();`.
4. `🏭️commit-and-secondary-systems`, `step_plant_bounded`: replace all `PlantStage` work with one loop per call: `LoopPlant::resolve(..)?.step(state.loop_loads.mean_w(i), outdoor_c)`, then add `output.purchases(loop_type)` to the `plant_*` fields and `pump_w`. Remove `PlantStage`/`PlantWork` if nothing else needs them.
5. Fan coils are still `None` and forced-air units are still built as electric baseboards: cooling loops carry load only once the zone stage builds `ZoneEquipment` from `ZoneEquipmentDesign` (step list in `hvac-wiring.md`). Baseboard heating connections work immediately.

## Mutations needed (artifact owner)

| Leaf | Payload | Refuses / inverse |
| --- | --- | --- |
| `plant-equipment/create` | full entity | duplicate id, inadmissible design / delete |
| `plant-equipment/delete` | id | listed by a loop (use `plant-loop/remove-equipment` first) / create |
| `plant-equipment/rename` | id, name | unknown id / old name |
| `plant-equipment/replace-design` | id, design | inadmissible / old design |
| `loop-pump/set` | full `LoopPump` | unknown loop, inadmissible / previous row or clear |
| `loop-pump/clear` | loop_id | no pump / set |
| `plant-connection/set` | full `PlantConnection` | unknown unit or loop, wrong loop type, both empty / previous or clear |
| `plant-connection/clear` | equipment_id | not connected / set |

Cascades: `plant-loop/delete` removes its pump and clears connection sides, `zone-equipment/delete` (and zone delete) removes its connection; each inverse restores them. `plant-loop/add-equipment` should refuse unknown or wrong-kind equipment. Snapshot, diff, schemas (JSON, TypeScript, proto, GraphQL, SQL), retained input, epJSON/IDF and editor controls need the three collections.

The demo model's loop lists `EntityId(61)` without equipment; give it real equipment and a pump, or it is reported `plant-loop-inoperable`.
