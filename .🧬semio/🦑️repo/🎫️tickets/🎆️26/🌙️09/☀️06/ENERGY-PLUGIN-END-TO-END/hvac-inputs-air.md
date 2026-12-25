# Air system inputs: central single-duct constant volume

Status: written and `rustfmt`-formatted, **not compiled, no Rust test run, no EnergyPlus comparison**. Nothing is mounted; until it is, air loops, outdoor air systems and setpoint managers stay ignored.

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`

## Files

| File | Content |
| --- | --- |
| `E/🔋️model/🌬️air-system-design/🦀️.rs` | input types and `AirSystemDesign::validate(&Model)` |
| `E/🌰️kernel/🌬️air-loop/🦀️.rs` | `central_air_step`, `terminal_reheat`, `AirPurchases::book` (`Ledger::book`), `AIR_COVERAGE`, `air_findings`, `AIR_TEXTS` (en, de) |
| `E/🌰️kernel/🌬️air-loop/🧪️tests/` | unit tests and JSON fixture |
| `T/🐍️hvac-air-oracle.py` | writes the fixture; `python3 -I` (ran) |

## Schema

Existing fields used: `ModelAirLoop.design_supply_air_flow_m3_s`, `.terminal_zone_ids`; `OutdoorAirSystem.air_loop_id`, `.min_oa_flow_m3_s`, `.economizer_enabled`; `SetpointManager.kind`, `.schedule_id`. `supply_node_id` and `return_node_id` are ignored.

New model collection `air_system_designs: Vec<AirSystemDesign>`:

| Field | Type, unit | Validation (refusal code) |
| --- | --- | --- |
| `id` | EntityId | unique (artifact) |
| `air_loop_id` | EntityId | existing loop (`air-design-loop`); one design per loop (artifact) |
| `availability_schedule_id` | ScheduleId; on when > 0 | existing schedule (artifact) |
| `setpoint_manager_id` | EntityId | existing; `Scheduled` needs `schedule_id` (`air-design-setpoint-manager`) |
| `minimum_supply_temperature_c`, `maximum_supply_temperature_c` | f64 °C; bound the zone-reset managers | finite, min <= max (`air-design-temperature-limits`) |
| `fan_pressure_pa`, `fan_efficiency` | f64 Pa, total efficiency; motor in air stream, draw-through | >= 0; (0, 1] (`air-design-fan`) |
| `heating`, terminal `reheat` | Option `{source: HeatSourceKind, efficiency, capacity_w}` | capacity > 0; efficiency (0, 1], heat pump COP >= 1 (`air-design-coil`) |
| `cooling` | Option `{capacity_w, cop, sensible_heat_ratio}` | > 0; ratio <= 1 (`air-design-coil`) |
| `economizer` | Option `DifferentialDryBulb \| DifferentialEnthalpy \| FixedDryBulb{lockout_c}` | present exactly when `economizer_enabled` (`air-design-economizer`) |
| `heat_recovery_effectiveness` | Option f64 sensible | (0, 0.95], needs an outdoor air system (`air-design-heat-recovery`) |
| `terminals` | Vec `{zone_id, supply_flow_m3_s per zone instance, reheat}` | exactly the loop's zones, flow > 0 (`air-design-terminals`); sum of flow × multiplier = loop flow (`air-design-flow`) |

A loop takes at most one outdoor air system, `0 <= min_oa <= supply` (`air-design-outdoor-air`).

## Mutations needed (artifact owner)

- `create-air-system-design`, `delete-air-system-design`, `replace-air-system-design` (whole design; refuse with the codes above).
- Refuse deleting an air loop, setpoint manager, zone or schedule a design references, and changes to loop flow or zones, outdoor air system or manager that would invalidate a design.
- Snapshot, diff, sqlite, JSON/TS/proto/GraphQL schemas, fixtures, epJSON import and export of the new collection.

## Mount lines

`E/🔋️model/🦀️.rs`:

```rust
#[path = "🌬️air-system-design/🦀️.rs"]
mod air_system_design;
pub use air_system_design::*;
```

and in `Model`: `pub air_system_designs: Vec<AirSystemDesign>,` (every constructor and fixture).

`E/🌰️kernel/🦀️.rs`:

```rust
extern crate semio_s_plugin_energy_engine_heat_recovery as heat_recovery;

#[path = "🌬️air-loop/🦀️.rs"]
pub mod air_loop;
```

`E/🌰️kernel/📦️packages/🦀️rust/Cargo.toml`, `[dependencies]`:

```toml
semio-s-plugin-energy-engine-heat-recovery = { workspace = true }
```

Coverage (`E/🌰️kernel/🧾️coverage/🦀️.rs`): replace the `setpoint_managers`, `air_loops`, `outdoor_air_systems` rows with the `AIR_COVERAGE` rows; remove the `air-loop`, `setpoint-manager`, `outdoor-air-system` texts and `out.add` lines; add `out.findings.extend(crate::air_loop::air_findings(model, &model.air_system_designs));`; end `coverage_text` with a fallback to `crate::air_loop::air_text`. Update its fixture.

Ledger `affected_end_uses`: add `"air-loop-invalid" | "air-loop-sensible" | "air-loop-cooling-constant" | "air-loop-heat-recovery"` to the arm holding `"air-loop"`.

## Kernel stage

1. State: per terminal zone `delivered_w` (D + R of the last step) and `conductance_w_k` (K, start 0); per system the `AirZoneSupply` rows and an hourly mean `AirPurchases`.
2. Once per substep, before the zone loop: resolve availability and scheduled setpoint, build `AirStepInput` from zone states, call `central_air_step` for each design that validates.
3. Balance solve phase 0 (both radiation branches): add `conductance_w_k` to the air diagonal and `source_w` to the air right-hand side.
4. End of the solve, when a target is set: `K = required_w / (target_temp_c - free_temp_c) - supply conductance` (skip if the difference is zero).
5. `ZoneEquipment` stage, before zone units: `terminal_reheat(.., work.remaining_heating_w)`; add heat to `delivered_w`, subtract from the remaining load, add purchases to the zone's `heating_electric_w` / `heating_gas_w` (the existing path books them with the multiplier).
6. After settle: `D = source_w - conductance_w_k * air temperature`; add `D + R` by sign to `heating_w` + `equipment_heating_w` or `cooling_w` + `equipment_cooling_w`.
7. Central purchases are building totals: in the pipeline facility booking call `AirPurchases::book(ledger)`; in the battery stage add the electricity entries of `purchases()` to `net_load_w`.

## Reuse check

- Used: `coils::heating_coil_output_w`, `heat_recovery::heat_recovery_exchange_w` (balanced flows, frost control off), `zone_hvac::UnitFan::power_w`.
- Not used: `air_system::simulate_air_system` (fixed 500/600 Pa fan pressures, VAV flow from `load / 50 000`, no supply setpoint); `coils::cooling_coil_output_w` (ad hoc apparatus dew point; outlet air does not remove the reported load); `fans::fan_power_w` (needs performance curves the model does not carry).

## Not covered

VAV, dual duct, DOAS, VRF, water coils on plant loops, humidity transport and control, ducts, plenums, relief and return fans, DX curves, frost control, exchanger drive power. EnergyPlus 25.2 comparison of a constant-volume reheat system is the open third-party validation.
