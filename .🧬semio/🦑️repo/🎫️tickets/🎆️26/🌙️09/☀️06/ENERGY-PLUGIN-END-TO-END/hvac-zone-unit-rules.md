# Zone forced-air unit rules

Written 2026-12-23. No `.rs` file was edited; nothing below is compiled or run in Rust.
`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`.

## Sources (EnergyPlus 9.6 documentation)

- IO = Input Output Reference, Group Zone Forced Air Units: <https://bigladdersoftware.com/epx/docs/9-6/input-output-reference/group-zone-forced-air-units.html>
- ER = Engineering Reference, Zone Equipment and Zone Forced Air Units: <https://bigladdersoftware.com/epx/docs/9-6/engineering-reference/zone-equipment-and-zone-forced-air-units.html>
- T = IO, Group HVAC Templates: <https://bigladdersoftware.com/epx/docs/9-6/input-output-reference/group-hvac-templates.html>

## Decisions

### 1. Fan and outdoor air alone must run when it helps

ER, "Unit Ventilator", COOLING/NO COIL (and IO, same cases): a unit without a cooling coil runs under a cooling load and
brings in outdoor air when it is colder than the return air; HEATING/NO COIL uses outdoor air warmer than the return air.

**Decision:** a coil is not a precondition. A cycling unit runs in a mode if running it moves heat the wanted way
(`coil + fan - ventilation > 0` for heating, `sensible coil - fan + ventilation > 0` for cooling).
We model one outdoor air flow, which is the `FixedAmount` control type. `VariablePercent` / `FixedTemperature`
modulation is not modelled.

### 2. Ventilation is continuous only if the fan is

IO, "Supply Air Fan Operating Mode Schedule Name" (fan coil, unit ventilator, unit heater): 0 = fan cycles with the coil,
greater than 0 = fan runs regardless of the coil, blank = cycling. IO, PTAC "No Load Outdoor Air Flow Rate": used only
with a continuous fan. ER, "Unit Heater": the fan runs without a load only with a continuous fan.

**Decision:** new flag `continuous_fan` on the forced-air design, default `false` (EnergyPlus blank).
`false`: no load, no fan, no outdoor air (unchanged). `true`: fan and outdoor air run the whole timestep at full fan flow;
only the coil part-loads, `PLR = (load - coil-off rate) / coil rate`, clamped to 0..1 (ER, PTAC "Cooling Operation").

Departures, all deliberate:

- ER/IO "Unit Ventilator" says the unit is off without a load even for outdoor air. We follow the PTAC, unit heater and
  fan coil `ConstantFanVariableFlow` behaviour ("whenever the unit is scheduled on") for every continuous unit.
- One flow for all modes, which is the PTAC default when the no-load flow is blank.
- No schedule: the flag is constant. No "fan operation during no heating" choice separate from the flag.

### 3. A stated COP is used as stated

T: the gross rated COP is capacity over compressor and condenser fan power, default 3.0; no 0.5 floor is documented.
The pages read give no lower bound. The model already refuses `cooling_cop <= 0`, which is the only bound we keep.

**Decision:** `compressor = load on coil / cop`; a cooler with `cop <= 0` is treated as absent. The same clamp on the
heat source (`efficiency.max(0.01)`, `cop.max(0.5)`) goes too.

## Rust changes

### `E/🌡️zone_hvac/🦀️.rs`

Variant:

```rust
ForcedAir { heater: Option<Heater>, cooler: Option<DxCooler>, fan: UnitFan, outdoor_air_m3_s: f64, continuous_fan: bool },
```

Docstrings: `ZoneEquipmentOutput` becomes "Delivered heat or cooling is the sign split of coil heat minus sensible coil
cooling plus fan heat minus the outdoor air load."; `simulate` becomes "A cycling unit runs fan, coil and outdoor air
together; a continuous fan keeps air moving and only the coil part-loads."

`consume`:

```rust
    fn consume(&self, coil_w: f64, output: &mut ZoneEquipmentOutput) {
        let purchased = |ratio: f64| if ratio > 0.0 { coil_w / ratio } else { 0.0 };
        match self.source {
            HeatSource::Electric { efficiency } => output.electric_heating_w = purchased(efficiency),
            HeatSource::Gas { efficiency } => output.gas_w = purchased(efficiency),
            HeatSource::HeatPump { cop } => output.compressor_w = purchased(cop),
        }
    }
```

Forced-air arm:

```rust
            ZoneEquipment::ForcedAir { heater, cooler, fan, outdoor_air_m3_s, continuous_fan } => {
                let fan_w = fan.power_w();
                let ventilation_w = outdoor_air_m3_s.clamp(0.0, fan.flow_m3_s.max(0.0)) * RHO_AIR_REF * CP_DRY_AIR * (request.zone_temperature_c - request.outdoor_temperature_c);
                let idle_w = fan_w - ventilation_w;
                let cooler = cooler.filter(|cooler| cooler.cop > 0.0);
                let heating_capacity = heater.map_or(0.0, |heater| heater.capacity_w.max(0.0));
                let total = cooler.map_or(0.0, |cooler| cooler.capacity_w.max(0.0));
                let sensible = total * cooler.map_or(0.0, |cooler| cooler.sensible_heat_ratio.clamp(0.0, 1.0));
                let (heating, cooling, run) = if continuous_fan {
                    let heating = if request.heating_load_w > 0.0 { part_load(request.heating_load_w - idle_w, heating_capacity) } else { 0.0 };
                    let cooling = if request.cooling_load_w > 0.0 && request.heating_load_w <= 0.0 { part_load(request.cooling_load_w + idle_w, sensible) } else { 0.0 };
                    (heating, cooling, 1.0)
                } else {
                    let heating = part_load(request.heating_load_w, heating_capacity + idle_w);
                    let cooling = if heating > 0.0 { 0.0 } else { part_load(request.cooling_load_w, sensible - idle_w) };
                    (heating, cooling, heating + cooling)
                };
                output.part_load_ratio = heating + cooling;
                output.heating_coil_w = heating * heating_capacity;
                output.cooling_coil_sensible_w = cooling * sensible;
                output.outdoor_air_loss_w = run * ventilation_w;
                output.fan_w = run * fan_w;
                let delivered = output.heating_coil_w - output.cooling_coil_sensible_w + run * idle_w;
                output.delivered_heating_w = delivered.max(0.0);
                output.delivered_cooling_w = (-delivered).max(0.0);
                if let Some(heater) = heater {
                    heater.consume(output.heating_coil_w, &mut output);
                }
                if let Some(cooler) = cooler {
                    output.compressor_w += cooling * total / cooler.cop;
                }
            }
```

`part_load` is unchanged (0 for a load or capacity not above 0).

### `E/🔋️model/⚙️hvac-entities/🦀️.rs`

The `design` field is not yet on `ZoneEquipmentAssignment`, so this lands before step 2 of `hvac-wiring.md`.

- `ForcedAir { .., outdoor_air_m3_s: f64, continuous_fan: bool }`.
- `ZoneEquipmentDesignParts = (ZoneEquipmentDesignTag, HeatSourceKind, [bool; 3], [f64; 7])`; flags are heating, cooling,
  continuous fan (docstring too).
- `parts()`: baseboard `[false; 3]`, forced air `[heating, cooling, continuous_fan]`.
- `from_parts`: destructure `[heating, cooling, continuous_fan]`; baseboard also requires `!continuous_fan`; pass the flag
  into `ForcedAir`. No other rule: a continuous fan without outdoor air or without coils is valid.
- `E/🔋️model/🧪️tests/🔬️unit/🦀️.rs`: `sections: [bool; 3]`.
- `E/🔋️model/🧪️tests/🧫️fixtures/zone-equipment-designs.json`: third `false` in every `sections`; add an accepted
  forced-air case with `true` and a refused baseboard with `true`.

Later wiring steps in `hvac-wiring.md` carry `continuous_fan` as one more flat boolean (snapshot, diff, sqlite, schemas,
mutation payloads, IDF/epJSON `supply_air_fan_operating_mode_schedule_name`: always-0 = false, always-1 = true).

### `E/🌰️kernel/🧮️zone-balance/🦀️.rs` (`BalanceStage::ZoneEquipment`)

A continuous unit must run without a remaining load and may push against it.

- Condition becomes `if assignment.zone_id == zone_id {` (an idle cycling unit returns zeros).
- Replace the two `clamp` lines and the two `remaining_*` subtractions:

```rust
let (heating, cooling) = (output.delivered_heating_w, output.delivered_cooling_w);
work.delivered_w += heating - cooling;
let remaining = work.remaining_heating_w - work.remaining_cooling_w - (heating - cooling);
work.remaining_heating_w = remaining.max(0.0);
work.remaining_cooling_w = (-remaining).max(0.0);
```

- Step 6 passes `continuous_fan` from the design into the engine `ZoneEquipment`.

Known limits: ideal loads are served before zone equipment, so they do not offset a continuous unit's outdoor air; a
continuous unit can move a zone out of the deadband within the timestep.

### Tests and fixtures (test first)

- `E/🌡️zone_hvac/🧪️tests/🔬️unit/🦀️.rs`: `continuous_fan: false` in `unit()`.
- `E/🌡️zone_hvac/🧪️tests/🧫️fixtures/🔣️.json`: add `"continuous_fan": false` to each `ForcedAir` row and append the
  cases of `hvac-zone-unit-cases.json`; mirror both in `🐍️reference.py`, taking `solve` from the new oracle.
- A kernel test for a continuous unit with no remaining load is still to be written.

## Expected values

`python3 -I 🐍️hvac-zone-unit-oracle.py` writes `hvac-zone-unit-cases.json` (13 cases) and rechecks the 6 fixture and
10 design cases: 0 changed. That includes "ventilator free cooling", which the present Rust cannot produce.

| Case | Delivered W (+ heat, - cooling) | Coil PLR | Compressor / gas W |
| --- | --- | --- | --- |
| cycling ventilator cools with colder outdoor air | -600.00 | 0.542 | 0.00 / 0.00 |
| cycling ventilator heats with warmer outdoor air | 500.00 | 0.469 | 0.00 / 0.00 |
| cycling ventilator stays off under warmer outdoor air | 0.00 | 0.000 | 0.00 / 0.00 |
| cycling unit without load brings no outdoor air | 0.00 | 0.000 | 0.00 / 0.00 |
| continuous unit without load ventilates cold air | -926.12 | 0.000 | 0.00 / 0.00 |
| continuous ventilator without load ventilates warm air | 1065.76 | 0.000 | 0.00 / 0.00 |
| continuous unit heats the load and the outdoor air | 800.00 | 0.736 | 0.00 / 2761.25 |
| continuous heat pump at capacity still loses to outdoor air | -6557.60 | 1.000 | 937.50 / 0.00 |
| continuous unit keeps the coil off when warm air covers heating | 1307.20 | 0.000 | 0.00 / 0.00 |
| continuous unit free cools without the compressor | -1348.64 | 0.000 | 0.00 / 0.00 |
| continuous unit tops up cooling with the compressor | -1800.00 | 0.472 | 629.83 / 0.00 |
| continuous unit cools warm outdoor air and the load | -1800.00 | 0.754 | 1005.40 / 0.00 |
| cooling COP below one half is used as stated | -1500.00 | 0.517 | 5172.41 / 0.00 |
