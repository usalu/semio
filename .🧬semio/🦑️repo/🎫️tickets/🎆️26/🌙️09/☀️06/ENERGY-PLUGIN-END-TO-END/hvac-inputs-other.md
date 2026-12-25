# Airflow network, refrigeration, water use, faults: inputs, mutations, mounting

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`.

State: new files only, nothing mounted, **no Rust compiled or run** (`rustfmt` parses and formatted them).
`python3 -I 🐍️hvac-other-oracle.py` ran and wrote the four fixtures. No EnergyPlus run was compared and the
Engineering Reference sections were not re-read online for this work. The water volume test passes only after
the ledger mount.

## New files

| Module (each with `🧪️tests/🔬️unit`, fixtures where a JSON case exists) | Kernel calls |
| --- | --- |
| `E/🫧️airflow_network/🕸️multizone` | `AfMultizone::{start, iterate, exchange}`: one Newton step per `iterate` |
| `E/❄️refrigeration/🗜️compressor-system` | `RefrigerationPlant::step(load, defrost, outdoor_c)` |
| `E/💧️water/🚰️use` | `WaterUse::step(fraction, 3600.0)` |
| `E/⚠️faults/🎯️parameters` | `Fault::{setpoint_c, boiler_efficiency, chiller, outdoor_air_fraction}` |
| `E/🧾️results/📒️ledger/🚰️water-volume` | `Ledger::book_water`, `water_monthly_m3` |
| `E/🌰️kernel/🧾️coverage/{🕸️airflow,🗜️refrigeration,🚰️water,🎯️faults}` | rows and en/de findings |

Field labels and refusals in en and de: `AIRFLOW_TEXTS`, `REFRIGERATION_TEXTS`, `WATER_TEXTS`, `FAULT_TEXTS`.

## Existing physics, verified and not reused

- `airflow_network::AirflowNetwork`: stack pressure is halved, wind is `cos(angle)` instead of stated `Cp`, one
  direction per link. Delete it with its tests and the `AfNode`/`AfLink` types when mounting.
- `refrigeration`: `DisplayCase`, `WalkIn`, `CompressorRack`, `RefrigerationCondenser`, `SecondaryLoop` carry invented
  constants (COP `2.5 + 0.05 (Te + 10)`, `0.85`, `150000`, fan per 100 kW). Delete when mounting.
- `water`: only peak flow times schedule applies; there is no pump model.
- `faults`: `SensorOffsetFault` and `DamperFault` reused. `RefrigerantChargeFault` has no fault type; `FoulingFault`
  needs a UA no coil states.

## Left ignored

- Coil fouling: coils are capacity based (`fault-coil-fouling`).
- Refrigerated case heat extraction from a zone, superheat and subcooling correction, walk-ins and secondary loops:
  need further inputs (`refrigeration-case-heat`).
- Rainwater, condensate, irrigation, tower make-up: not water use entities in the model.
- Airflow: ducted distribution, fans and controlled venting.

## Schema (no field has a default)

### `airflow_network: Option<AirflowNetworkDefinition>` (replaces `zone_node_ids`, `outdoor_node_id`, `link_ids`)

| Field | Type, unit | Validation (refusal) |
| --- | --- | --- |
| `zone_ids` | `Vec<EntityId>` | non empty, unique, existing (`airflow-zones`) |
| `wind_speed_ratio` | f64, - | (0, 2] (`airflow-wind-speed-ratio`) |
| `paths[].id` | `EntityId` | unique |
| `paths[].zone_id`, `neighbour` | `EntityId`; `Zone(EntityId)` or `Outdoors { wind_pressure_coefficients }` | network zones, differing (`airflow-zone-reference`); 1..36 values in [-2, 2] at 0°, 360/n°, ... from north (`airflow-wind-coefficients`) |
| `paths[].elevation_m` | f64, m | finite |
| `paths[].component` `Crack` | `flow_coefficient_kg_s` (kg/s at 1 Pa, 20 °C, dry), `flow_exponent` | > 0 (`airflow-coefficient`); [0.5, 1] (`airflow-exponent`) |
| `paths[].component` `Opening` | `discharge_coefficient`, `width_m`, `height_m` | (0, 1] (`airflow-discharge`); > 0 (`airflow-opening-size`) |
| `paths[].schedule_id` | `Option<ScheduleId>`, open fraction, openings only | exists |
| whole network | | every zone reaches outdoors (`airflow-isolated-zone`) |

Mutations: `create-airflow-network`, `delete-airflow-network`, `change-airflow-wind-speed-ratio`,
`add-airflow-zone`, `remove-airflow-zone` (refused while a path uses it), `create-airflow-path`,
`delete-airflow-path`, `replace-airflow-path-component`, `change-airflow-path-elevation`,
`change-airflow-path-neighbour`, `change-airflow-path-schedule`.

### `RefrigerationSystemConfig`

| Field | Type, unit | Validation (`refrigeration-…`) |
| --- | --- | --- |
| `design_load_w` (exists) | f64 W | >= 0 (`load`) |
| `load_schedule_id` (new) | `ScheduleId` fraction | exists (`fraction`) |
| `defrost_schedule_id` (exists, now defrost only) | `ScheduleId` fraction | exists (`fraction`) |
| `evaporating_temperature_c` | f64 °C | < lowest condensing (`evaporating`) |
| `compressor_count` | u32 | > 0 (`compressors`) |
| `capacity_coefficients`, `power_coefficients` | `[f64; 10]` AHRI 540, W | finite, positive at the operating point (`curve`) |
| `condenser_rated_rejection_w` | f64 W | > 0 (`condenser`) |
| `condenser_rated_temperature_difference_k` | f64 K | > 0 (`temperature-difference`) |
| `condenser_fan_power_w` | f64 W | >= 0 (`fan`) |
| `minimum_condensing_temperature_c`, `maximum_condensing_temperature_c` | f64 °C | min < max (`condensing-range`) |
| `defrost_power_w` | f64 W, 0 for off cycle | >= 0 (`defrost`) |

Remove `case_count`. Above the highest condensing temperature the compressors trip and the load is unmet.
Mutations: `create`/`delete-refrigeration-system` carry all fields; `change-refrigeration-design-load`,
`-load-schedule`, `-defrost-schedule`, `-evaporating-temperature`, `-compressor-count`, `-defrost-power`;
`replace-refrigeration-compressor` (both coefficient sets), `replace-refrigeration-condenser` (rejection,
difference, fan, both limits: validity is coupled).

### `WaterSystemConfig`

| Field | Type, unit | Validation |
| --- | --- | --- |
| `peak_flow_l_s` (exists, total of the system, hot and cold) | f64 l/s | >= 0 (`water-peak-flow`) |
| `schedule_id` (exists) | `ScheduleId` fraction | 0..1 (`water-fraction`) |
| `pumping_head_pa` (new) | f64 Pa, 0 = mains pressure | >= 0 (`water-pumping-head`) |
| `pump_efficiency` (new) | f64 | (0, 1] (`water-pump-efficiency`) |

Remove `fixture_count`. Service hot water draws are not added to the volume: the water system states the total.
Mutations: create/delete carry all fields; new `change-water-system-pumping-head`, `-pump-efficiency`.

### `FaultDefinition`

`id`, `target_equipment_id`, `severity` f64 [0, 1], `availability_schedule_id` (renames `start_schedule_id`;
effect = severity × schedule value), `parameters` (replaces `fault_type`):

| Variant | Fields | Validation | Target |
| --- | --- | --- | --- |
| `ThermostatOffset` | `offset_k` K, positive reads high | abs <= 20 (`fault-offset`) | thermostat |
| `BoilerDegradation` | `efficiency_factor` | (0, 1] (`fault-factor`) | boiler |
| `ChillerFouling` | `capacity_factor`, `cop_factor` | (0, 1] | chiller |
| `DamperStuck` | `stuck`: `Closed`, `Open`, `Leaking { leakage_fraction }` | (0, 1] (`fault-leakage`) | outdoor air system of an air loop |
| `CoilFouling` | none | | any: ignored |

Mutations: `create`/`delete-fault` carry all fields; `replace-fault-parameters`, `change-fault-severity`,
`change-fault-availability-schedule`, `change-fault-target`. Two faults of one kind on one target: refuse.

## Mount lines

Every new field also goes into snapshot state, diff, sqlite, schemas, epJSON, DSL assets, fixtures, both
languages, and `require_schedule` in the model aggregate. Binary tags: next free in `📓️mutation-tag-ledger.md`.

### Modules and manifests

```rust
// E/🫧️airflow_network/🦀️.rs
#[path = "🕸️multizone/🦀️.rs"]
pub mod multizone;
// E/❄️refrigeration/🦀️.rs
#[path = "🗜️compressor-system/🦀️.rs"]
pub mod compressor_system;
// E/💧️water/🦀️.rs
#[path = "🚰️use/🦀️.rs"]
pub mod use_step;
// E/⚠️faults/🦀️.rs
#[path = "🎯️parameters/🦀️.rs"]
pub mod parameters;
// E/🧾️results/📒️ledger/🦀️.rs
#[path = "🚰️water-volume/🦀️.rs"]
mod water_volume;
pub use water_volume::*;
```

```toml
# [dev-dependencies] of airflow_network, refrigeration, water, faults
serde_json = { workspace = true }
# [dependencies] of refrigeration and water
semio-s-plugin-energy-engine-results = { workspace = true }
# [dependencies] of kernel
semio-s-plugin-energy-engine-airflow-network = { workspace = true }
semio-s-plugin-energy-engine-refrigeration = { workspace = true }
semio-s-plugin-energy-engine-water = { workspace = true }
semio-s-plugin-energy-engine-faults = { workspace = true }
```

`E/🌰️kernel/🦀️.rs`: `extern crate semio_s_plugin_energy_engine_{airflow_network as airflow_network, refrigeration as refrigeration, water as water, faults as faults};` as four lines.

### Ledger (water volume)

`E/🧾️results/📒️ledger/🦀️.rs`: in `extent`, `let summary = BOOK_BYTES + WATER_BYTES + ...`; in `admit`,
`let columns = book + BOOK_BYTES + WATER_BYTES;`.
`E/🧾️results/📒️ledger/👁️view/🦀️.rs`, between the meter loop and the column loop, plus a
`water_monthly_m3: [f64; 12]` field on the figures (shown with `water_volume_m3` of `WATER_TEXTS`):

```rust
        let mut water_monthly_m3 = [0.0; 12];
        for month in &mut water_monthly_m3 {
            *month = cursor.f64()?;
        }
```

`E/🌰️kernel/⚙️config-and-state`: `DeliveredEnergy.water_m3: f64`, in `scaled` `water_m3: self.water_m3 * factor,`;
`accumulate_delivered`: `water_m3: total.water_m3 + step.water_m3,`.
`E/🧪️sim/🔍️pipeline/🦀️.rs`, after the `facility_purchases` loop: `ledger.book_water(delivered.water_m3);`

### Refrigeration and water (`E/🌰️kernel/🏭️commit-and-secondary-systems`)

`step_refrigeration`, replacing the booking after `defrost` and `load` are looked up (two lookups: hold the
first value in a `TimestepWork.first_schedule_value: Option<f64>`):

```rust
        let plant = refrigeration::compressor_system::RefrigerationPlant { design_load_w: system.design_load_w, evaporating_temperature_c: system.evaporating_temperature_c, compressor_count: system.compressor_count, capacity_coefficients: system.capacity_coefficients, power_coefficients: system.power_coefficients, condenser_rated_rejection_w: system.condenser_rated_rejection_w, condenser_rated_temperature_difference_k: system.condenser_rated_temperature_difference_k, condenser_fan_power_w: system.condenser_fan_power_w, minimum_condensing_temperature_c: system.minimum_condensing_temperature_c, maximum_condensing_temperature_c: system.maximum_condensing_temperature_c, defrost_power_w: system.defrost_power_w };
        if let Ok(step) = plant.step(load, defrost, self.weather.current.dry_bulb_c) {
            state.delivered_total.refrigeration_w += step.purchase().2;
        }
```

`step_water`, replacing the last line:

```rust
        let system = water::use_step::WaterUse { peak_flow_l_s: system.peak_flow_l_s, pumping_head_pa: system.pumping_head_pa, pump_efficiency: system.pump_efficiency };
        if let Ok(step) = system.step(schedule, 3600.0) {
            state.delivered_total.water_pump_w += step.purchase().2;
            state.delivered_total.water_m3 += step.volume_m3;
        }
```

`facility_purchases` already books both fields through `Ledger::book`. A run must not start with a refusal
(`refusal()` per system becomes a severe diagnostic in `🧪️sim`); the `Err` arms drop the hour.

### Airflow (`E/🌰️kernel`)

- `📋️timestep-job-types`: replace `airflow_zone_node`, `airflow_flow_m3_s` and the stages `AirflowNode`,
  `AirflowLink` by one stage `AirflowSolve`; `TimestepWork` gains `airflow: Option<AirflowWork>` holding the
  `AfMultizone`, zone states, open fractions, `AfSolve` and `Vec<AfZoneExchange>`, reset each substep.
  `ZoneLoads` gains `mixing_w_k`, `mixing_temperature_c`, `mixing_mass_kg_s`, `mixing_humidity_ratio`.
- `🧭️zone-preparation`: when `zone_cursor == 0`, gather zone air of the previous substep and the open
  fractions, `start`, then one `iterate` per call until it returns `true` or `config.tolerances.max_iterations`
  is reached (report non convergence with `residual_kg_s`), then `exchange`. Delete the `0.01 * (...)^0.65`
  formula. For zones in `zone_ids` skip the `Infiltration` stage.
  Publish: `outdoor_air_m3_s: infiltration + exchange.outdoor_air_m3_s + mechanical`, plus the four mixing fields.
  Conditions: `outdoor` = dry bulb and `step_weather.humidity_ratio`; speed, direction, pressure from `weather.current`.
- `🧮️zone-balance`, `unit_solve`: add `+ loads.mixing_w_k * loads.mixing_temperature_c` to `air_rhs_w` and
  `loads.mixing_w_k` wherever `outdoor` enters the diagonal. `unit_commit`: pass mass
  `outdoor_mass_flow + loads.mixing_mass_kg_s` and the mass weighted humidity of both to `next_humidity_ratio`.

The exchange books no energy: it changes zone loads.

### Faults

- Thermostat: in `🧭️zone-preparation`, a stage after `Thermostat` walking `model.faults` whose target is a
  thermostat of the zone, one availability lookup each:
  `heating = fault.setpoint_c(heating, availability); cooling = fault.setpoint_c(cooling, availability);`
  then copy both into `work.thermostat`.
- Boiler and chiller: in `💧️hydronic-plant`, apply `boiler_efficiency` to `nominal_efficiency` and `chiller` to
  `reference_capacity_w`, `reference_cop` on a copy of the design before `draw_unit` and `available_w`.
- Damper: `🌬️air-loop`, `central_air_step`, before `let mixed_c`: `fraction = fault.outdoor_air_fraction(fraction, availability);`
  with `AirStepInput.damper: Option<(Fault, f64)>`; heat recovery then follows the faulty fraction.
- Delete the current ideal loads load scaling for faults.

### Coverage (`E/🌰️kernel/🧾️coverage/🦀️.rs`)

```rust
#[path = "🕸️airflow/🦀️.rs"]
mod airflow;
#[path = "🗜️refrigeration/🦀️.rs"]
mod refrigeration_coverage;
#[path = "🚰️water/🦀️.rs"]
mod water_coverage;
#[path = "🎯️faults/🦀️.rs"]
mod fault_coverage;
```

`DECLARATION`: replace the four rows by `airflow::ROW`, `refrigeration_coverage::ROW`, `water_coverage::ROW`,
`fault_coverage::ROW`. `COVERAGE_TEXTS`: remove `airflow-network`, `refrigeration`, `water`, `fault`,
`fault-without-target`; add `LAGGED_TEXT`, `INFILTRATION_TEXT`, `CASE_HEAT_TEXT`, `COIL_TEXT`, `TARGET_TEXT`.
`coverage_findings`: `LAGGED_CODE` (Approximated, network zones), `INFILTRATION_CODE` (Ignored, infiltrations of
network zones), `CASE_HEAT_CODE` (Approximated, refrigeration systems), `COIL_CODE` (Ignored, coil fouling),
`TARGET_CODE` (Ignored, targets of the wrong kind). `affected_end_uses`: those five codes affect
`[Heating, Cooling]`; remove `water`, `refrigeration`, `fault`, `fault-without-target`, `airflow-network`.
Update the coverage fixture and the kernel tests that expect the old figures.
