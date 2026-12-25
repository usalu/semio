# Domestic hot water: inputs, mutations, mounting

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`.

State: new files written, nothing mounted, **no Rust compiled or run**. `rustfmt` parses them. The Python
oracle ran and wrote the fixtures, including its own energy balance check.

## New files

- `E/🚿️shw/🔥️mixed-storage/🦀️.rs`: `ShwTank`, `ShwTank::step`, `ShwStep::purchase`, `ShwTank::refusal`, `SHW_TEXTS`, `shw_text`
- `E/🚿️shw/🔥️mixed-storage/🧪️tests/{🔬️unit/🦀️.rs, 🧫️fixtures/🔣️.json}`
- `E/🌰️kernel/🧾️coverage/🚿️shw/🦀️.rs`: coverage row and heat pump finding (en, de)
- `🐍️hvac-shw-oracle.py` (ticket): `python3 -I` regenerates the fixtures

## Method

EnergyPlus Engineering Reference, "Water Thermal Tanks (includes Water Heaters)", mixed tank
(`WaterHeater:Mixed`, Modulate control). Exact solution per step, split where the tank meets the setpoint.
Not compared against an EnergyPlus run; the section was not re-read online for this work.

## Fields of `ShwSystemConfig` (no defaults; all required)

| Field | Type, unit | Validation | Status | Refusal |
| --- | --- | --- | --- | --- |
| `storage_volume_m3` | f64, m³ | > 0 | exists | `shw-volume` |
| `ua_w_per_k` | f64, W/K | >= 0 | new | `shw-loss-coefficient` |
| `source` | `HeatSourceKind` | enum | new | |
| `efficiency` | f64, - | electricity, gas: (0, 1]; heat pump COP: >= 1 | new | `shw-efficiency`, `shw-cop` |
| `heater_capacity_w` | f64, W thermal | > 0 | exists | `shw-capacity` |
| `setpoint_c` | f64, °C | (0, 100) | exists | `shw-setpoint` |
| `mains_temperature_c` | f64, °C | [0, setpoint) | new | `shw-mains-temperature` |
| `ambient_temperature_c` | f64, °C | finite | new | `shw-ambient-temperature` |
| `peak_draw_l_s` | f64, l/s at tank temperature | >= 0 | new | `shw-peak-draw` |
| `schedule_id` | `ScheduleId`, fraction 0..1 | must exist | exists | `shw-draw-fraction` |

The draw is tank water, not mixed tap water: state the flow leaving the tank.

## Mutations (artifact owner)

- `create-shw-system`: payload gains `uaWPerK`, `source`, `efficiency`, `mainsTemperatureC`,
  `ambientTemperatureC`, `peakDrawLS`; refuses what `ShwTank::refusal` refuses.
- New `change-shw-system-loss-coefficient`, `-mains-temperature`, `-ambient-temperature`, `-peak-draw`.
- New `replace-shw-system-heater { source, efficiency }`: both at once, because validity is coupled.
- Existing `change-heater-capacity`, `change-storage-volume`, `change-setpoint`: apply the same ranges
  (a setpoint at or below mains temperature refuses).
- `delete-shw-system` inverse restores all fields. Binary tags: next free in `📓️mutation-tag-ledger.md`.
- The same fields go into snapshot state, diff, sqlite, schemas, epJSON, DSL assets and fixtures.

## Mount lines

`E/🚿️shw/🦀️.rs`, before `#[cfg(test)]`:

```rust
#[path = "🔥️mixed-storage/🦀️.rs"]
pub mod mixed_storage;
```

`E/🚿️shw/📦️packages/🦀️rust/Cargo.toml`:

```toml
# [dependencies]
semio-s-plugin-energy-engine-model = { workspace = true }
semio-s-plugin-energy-engine-results = { workspace = true }
# new section
[dev-dependencies]
serde_json = { workspace = true }
```

`E/🔋️model/⚙️hvac-entities/🦀️.rs`, in `ShwSystemConfig` after `schedule_id`:

```rust
    pub ua_w_per_k: f64,
    pub source: HeatSourceKind,
    pub efficiency: f64,
    pub mains_temperature_c: f64,
    pub ambient_temperature_c: f64,
    pub peak_draw_l_s: f64,
```

`E/🔋️model/🧬️model-aggregate-and-fixtures/🦀️.rs`, beside the other `require_schedule` loops:

```rust
        for system in &self.shw_systems {
            require_schedule(system.schedule_id, "service hot water draw");
        }
```

`E/🌰️kernel/📦️packages/🦀️rust/Cargo.toml`: `semio-s-plugin-energy-engine-shw = { workspace = true }`

`E/🌰️kernel/🦀️.rs`: `extern crate semio_s_plugin_energy_engine_shw as shw;`

`E/🌰️kernel/⚙️config-and-state/🦀️.rs`:

```rust
// DeliveredEnergy, after shw_electric_w
    pub shw_gas_w: f64,
// facility_purchases: return type [(Carrier, EndUse, f64); 4], add
(Carrier::NaturalGas, EndUse::WaterSystems, self.shw_gas_w)
// scaled
            shw_gas_w: self.shw_gas_w * factor,
// SimulationModel
    pub(crate) shw_temperatures_c: Vec<f64>,
// Default
            shw_temperatures_c: Vec::new(),
// impl SimulationModel
    /// 🚿️ One tank temperature per system, each starting at its setpoint.
    pub fn admit_hot_water(&mut self, systems: &[model::ShwSystemConfig]) -> Result<(), std::collections::TryReserveError> {
        self.shw_temperatures_c.try_reserve_exact(systems.len().saturating_sub(self.shw_temperatures_c.len()))?;
        self.shw_temperatures_c.extend(systems.iter().skip(self.shw_temperatures_c.len()).map(|system| system.setpoint_c));
        Ok(())
    }
```

`E/🌰️kernel/🧰️kernel-helpers/🦀️.rs`, `accumulate_delivered`: `shw_gas_w: total.shw_gas_w + step.shw_gas_w,`

`E/🌰️kernel/🏭️commit-and-secondary-systems/🦀️.rs`, replace the last two lines of `step_service_hot_water`
(the `0.3` booking and the cursor increment above it):

```rust
        let tank = shw::mixed_storage::ShwTank { storage_volume_m3: system.storage_volume_m3, ua_w_per_k: system.ua_w_per_k, source: system.source, efficiency: system.efficiency, heater_capacity_w: system.heater_capacity_w, setpoint_c: system.setpoint_c, mains_temperature_c: system.mains_temperature_c, ambient_temperature_c: system.ambient_temperature_c, peak_draw_l_s: system.peak_draw_l_s };
        if let Some(temperature_c) = state.shw_temperatures_c.get_mut(self.secondary_cursor) {
            if let Ok(step) = tank.step(*temperature_c, schedule, 3600.0) {
                *temperature_c = step.temperature_c;
                match step.purchase() {
                    (results::ledger::Carrier::NaturalGas, _, watts) => state.delivered_total.shw_gas_w += watts,
                    (_, _, watts) => state.delivered_total.shw_electric_w += watts,
                }
            }
        }
        self.secondary_cursor += 1;
```

`Ledger::book` is reached through `facility_purchases`, as for the other building systems.

The `Err` arm above drops the hour, so refusals must stop a run before it starts:

- `E/🧪️sim/🏃️run/🦀️.rs`, after `admit_batteries`:
  `if self.state.as_mut().expect("state exists while reserving tanks").admit_hot_water(&self.model.shw_systems).is_err() { return self.begin_fault(); }`
- Where `🧪️sim` turns model validation into diagnostics: one severe diagnostic per system with
  `ShwTank::refusal`, and one for a draw schedule with values outside 0..1. The model crate cannot do
  this itself: `shw` depends on it.
- Test harness `E/🌰️kernel/🦀️.rs` (near its `admit_batteries` call): call `admit_hot_water` too.

`E/🌰️kernel/🧾️coverage/🦀️.rs`:

```rust
#[path = "🚿️shw/🦀️.rs"]
mod shw;
// DECLARATION: replace the shw_systems row
    shw::ROW,
// COVERAGE_TEXTS: replace the "service-hot-water" entry
    shw::HEAT_PUMP_TEXT,
// coverage_findings: replace the "service-hot-water" line
    out.add(shw::HEAT_PUMP_CODE, "shw_systems", Approximated, model.shw_systems.iter().filter(|system| system.source == crate::model::HeatSourceKind::HeatPump).map(|system| id(system.id)));
```

`E/🧾️results/📒️ledger/🦀️.rs`, `affected_end_uses`: replace `"service-hot-water" | "solar-thermal"` with
`"service-hot-water-heat-pump" | "solar-thermal"`.

## Tests to update when mounting

- `E/🌰️kernel/🧪️tests/🔬️unit/🦀️.rs`: both `ShwSystemConfig` literals (lines 270, 337) need the new
  fields, and their expected hot water figures change.
- Coverage fixture `E/🌰️kernel/🧾️coverage/🧪️tests/🧫️fixtures/🔣️.json`: new fields on the system, one probe
  or `without_effect` entry per new honoured field, finding code renamed (heat pump source to trigger it).
- Other places building `ShwSystemConfig`: artifact state read, sqlite systems, `create` diff and inverse.

## Defects found in the existing `E/🚿️shw/🦀️.rs` (not reused, not edited)

- `MixedWaterHeater`: sizes heat to the deficit, then applies efficiency to the water side and divides by it
  again for fuel, so the setpoint is never reached; explicit hour-long step; clamps discard energy;
  invented 50 W gas parasitic.
- `HeatPumpWaterHeater`: invented COP derating (3 %/K, floor 1.5) and 50 W parasitic.
- `HotWaterFixture::draw_flow_kg_s`: the mix ratio is always 1.
- `StandbyLoss`: drops heat gain from warmer surroundings.

Once mounted, delete these types and their tests.

## Open in `props` (reused here)

`water_density(60)` gives 966.0 kg/m³ (IAPWS about 983.2) and `water_cp_j_per_kg_k(60)` 4155.8 J/(kg K)
(about 4185): draw energy is about 2.4 % low at 60 °C. Fix in `E/🧰️props`, then update the two formulas
in the oracle and rerun it.
