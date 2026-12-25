# Engine next edits

`E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`. `A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any` (other session).
Line numbers as read on 2026-12-23; anchor on the old text. Nothing was compiled or run.

## Public names the editor will use

| Name (`results::ledger`) | Meaning |
| --- | --- |
| `LedgerFigures::sizing_basis: Option<SizingBasis>` | design conditions; `default_conditions == true` means `SizingConfig::default()` |
| `SizingBasis { heating, cooling: DesignCondition, sizing_factor, safety_factor: f64, default_conditions: bool }` | |
| `DesignCondition { name: String, month, day: u8, dry_bulb_max_c, daily_range_k: f64, humidity: DesignHumidity, wind_speed_m_s: f64, solar_model: bool }` | |
| `DesignHumidity::{Wetbulb(f64), Dewpoint(f64), Relative(f64)}` | °C, °C, 0..1 |
| `ZoneFigures::sizing: Option<ZoneSizing>` | `None` until the run has sized |
| `ZoneSizing { heating, cooling: SizedLoad }`, `SizedLoad { load_w, flow_m3_s: f64 }` | one zone, multiplier not applied |
| `ZoneFigures::{below_heating_setpoint_hours, above_cooling_setpoint_hours}: u32` | hours outside the band |
| `SETPOINT_TOLERANCE_K: f64 = 0.2` | |

Coverage codes: `zone-equipment-as-baseboard` (replaces `zone-equipment-as-electric-baseboard`), `zone-equipment-as-forced-air` (new).

The editor must say that sizing is an estimate. `📏️sizing` does not simulate the design days: heating = `0.3 * A * (20 - Theat) * 1.15`, cooling = `0.3 * A * (Tcool - 24) * 1.15 + ventilation term`, `A` = sum of the zone's surface areas.
Suggested texts: "Estimate from default design conditions (−10 °C / 35 °C, factor 1.15), not from the model" / "Schätzung mit Standard-Auslegungsbedingungen (−10 °C / 35 °C, Faktor 1,15), nicht aus dem Modell".
Suggested columns: "Below heating setpoint [h]" / "Unter Heizsollwert [h]", "Above cooling setpoint [h]" / "Über Kühlsollwert [h]"; keep "Unmet heating/cooling [h]" for the load left undelivered.

---

## 1a. HVAC step 2: add `design` (all rows default)

New field, last in every list: `design: ZoneEquipmentDesign`. JSON default: `{"Baseboard":{"source":"Electricity","efficiency":1.0}}`. Literal in Rust: `design: Default::default()`.
Engine and artifact edits must land together.

### Engine

| File | Line | Edit |
| --- | --- | --- |
| `E/🔋️model/⚙️hvac-entities/🦀️.rs` | after 84 (`pub cooling_capacity_w: f64,` of `ZoneEquipmentAssignment`) | `pub design: ZoneEquipmentDesign,` |
| `E/🔋️model/🧪️tests/🔬️unit/🦀️.rs` | 166 | add `design: Default::default()` to the literal |
| `E/🌰️kernel/🧪️tests/🔬️unit/🦀️.rs` | 38, 53, 236, 267 | same |
| `E/🌰️kernel/🧾️coverage/🦀️.rs` | 49 | `&["priority", "cooling_capacity_w"]` -> `&["priority", "cooling_capacity_w", "design"]` (interim, step 6 changes it) |
| `E/🌰️kernel/🧾️coverage/🧪️tests/🧫️fixtures/🔣️.json` | `model.zone_equipment` (rows 71, 72, 92) | add `"design": <default>` |
| same | `without_effect` | add `{"field":"zone_equipment.design","reason":"Step 6 builds the unit from it."}` |

No edit: `🧪️sim` retirement, census and wire (the row stays `Copy`, no heap).

### Artifact (`A`, other session)

| File | Line | Edit |
| --- | --- | --- |
| `A/🧬️schema/📸️snapshot/🧳️state/🦀️.rs` | after 207 (`pub cooling_capacity_w: f64,` of `StateZoneEquipmentAssignment`) | `pub design: SealedShared<ZoneEquipmentDesign>,` and add `ZoneEquipmentDesign` to the `use` naming `ZoneEquipmentType` |
| `A/🧬️schema/📸️snapshot/🧳️state/🔺️diff/🦀️.rs` | 146-152 | add ` design:SealedShared<ZoneEquipmentDesign>,` |
| `A/🧬️schema/🔺️diff/🧱️entities/🦀️.rs` | 303-310 | add `Set design: crate::model::ZoneEquipmentDesign,` |
| `A/🧵️simulation-session/🧮️retained-input/🦀️.rs` | 463-479 | add `design: *item.design.get(),` |
| `A/🧬️schema/🧬️mutations/🔧️zone-equipment/🛠️create/🔺️diff/🦀️.rs` | 29-36 | add `design: Default::default(),` (inverse of delete needs step 4) |
| `A/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql` | 37 | see below |
| `A/🚪️io/🪶️sqlite/📸️snapshot/📏️cells/🦀️.rs` | 37 | `("energy_zone_equipment",13),` -> `("energy_zone_equipment",38),` |
| same | 150 | see below |
| `A/🚪️io/🪶️sqlite/📸️snapshot/⚙️systems/🦀️.rs` | 9, 37, 65 | see below |
| `A/✏️editor/📊️results/📑️report/🧪️tests/🦀️.rs` | 143 | add `design: Default::default()` |
| `A/🧬️schema/🧬️mutations/🧪️tests/🔬️middle-row-laws/🦀️.rs` | 216 | same |
| `A/🧬️schema/🧬️mutations/🔧️zone-equipment/*/🧪️tests/*/🦀️.rs` | 20 | same, in: change-type (refuses, swaps), change-zone (refuses, moves), delete (refuses, drops), change-cooling-capacity (uprates, refuses), change-priority (demotes-it, refuses), change-heating-capacity (uprates, refuses) |
| `A/🧪️tests/🧫️fixtures/🧬️mutations/🔧️zone-equipment/**/📸️snapshot/{⬅️before,➡️after}/🔣️.json` | every `zone_equipment` row | add `"design": <default>` |
| `A/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json` | row at 313 | add `"design": <default>`; line 760 `"populatedBinary64Fields": 173` -> `180` |

The epJSON importer builds no `ZoneEquipmentAssignment` (only ideal loads), so it needs no edit. Schema files (JSON, TS, proto, GraphQL, Python generator) are step 3; their parity tests fail until then.

SQL line 37, insert after `cooling_capacity_w REAL,`:

```sql
design TEXT NOT NULL CHECK(design IN ('Baseboard','ForcedAir')), heat_source TEXT NOT NULL CHECK(heat_source IN ('Electricity','NaturalGas','HeatPump')), heating INTEGER NOT NULL CHECK(heating IN (0,1)), cooling INTEGER NOT NULL CHECK(cooling IN (0,1)), efficiency REAL, cooling_cop REAL, sensible_heat_ratio REAL, fan_flow_m3_s REAL, fan_pressure_pa REAL, fan_efficiency REAL, outdoor_air_m3_s REAL,
```

and before the closing `)`, after `cooling_capacity_w_ieee754_class TEXT NOT NULL`, one `<name>_ieee754_bits INTEGER NOT NULL, <name>_ieee754_class TEXT NOT NULL` pair for each of the seven new REAL columns, in that order. Total 38 columns.

`⚙️systems`:

```rust
// 9
const ZONE_EQUIPMENT:&[FloatColumn]=&[FloatColumn::Binary64(7),FloatColumn::Binary64(8),FloatColumn::Binary64(13),FloatColumn::Binary64(14),FloatColumn::Binary64(15),FloatColumn::Binary64(16),FloatColumn::Binary64(17),FloatColumn::Binary64(18),FloatColumn::Binary64(19)];
// 37
 for(n,v)in m.zone_equipment.iter().enumerate(){let(tag,source,[heating,cooling],d)=v.design.parts();let tag=match tag{ZoneEquipmentDesignTag::Baseboard=>"Baseboard",ZoneEquipmentDesignTag::ForcedAir=>"ForcedAir"};let source=match source{HeatSourceKind::Electricity=>"Electricity",HeatSourceKind::NaturalGas=>"NaturalGas",HeatSourceKind::HeatPump=>"HeatPump"};emit(p,"energy_zone_equipment",n,&[i(v.id.0),i(v.zone_id.0),Cell::Text(zone_equipment(&v.equipment_type)),i(u32::from(v.priority)),Cell::Real(v.heating_capacity_w),Cell::Real(v.cooling_capacity_w),Cell::Text(tag),Cell::Text(source),b(heating),b(cooling),Cell::Real(d[0]),Cell::Real(d[1]),Cell::Real(d[2]),Cell::Real(d[3]),Cell::Real(d[4]),Cell::Real(d[5]),Cell::Real(d[6])],ZONE_EQUIPMENT)?;}
// 65: r.rows("energy_zone_equipment",1,20,ZONE_EQUIPMENT), and before the push
let design=ZoneEquipmentDesign::from_parts((scalar(v,9,&["Baseboard","ForcedAir"])?,scalar(v,10,&["Electricity","NaturalGas","HeatPump"])?,[boolean(v,11)?,boolean(v,12)?],[v.real(13)?,v.real(14)?,v.real(15)?,v.real(16)?,v.real(17)?,v.real(18)?,v.real(19)?])).ok_or_else(||invalid("Energy zone equipment design differs"))?;
// and add `design` to the literal
```

`📏️cells` line 150, replace the `collection(m,"zone_equipment",…)` call:

```rust
 for v in items(member(m,"zone_equipment",n)?)?{
  let mut bytes=add(24,fields(v,&[("id",U32),("zone_id",U32),("equipment_type",Enum(&["Baseboard","Radiant","FanCoil","Ptac","VrfTerminal","Erv","UnitHeater","WaterToAirHp"])),("priority",U8),("heating_capacity_w",Float),("cooling_capacity_w",Float)],n)?)?;
  let D::Object(design)=member(v,"design",n)? else{return Err(invalid("Energy zone equipment design differs"))};
  let[(tag,parts)]=&design[..] else{return Err(invalid("Energy zone equipment design differs"))};
  let source=("source",Enum(&["Electricity","NaturalGas","HeatPump"]));
  let(roles,unused):(Roles<'_>,usize)=match tag.as_str(){"Baseboard"=>(&[source,("efficiency",Float)],2*8+6*22),"ForcedAir"=>(&[source,("heating",Bool),("efficiency",Float),("cooling",Bool),("cooling_cop",Float),("sensible_heat_ratio",Float),("fan_flow_m3_s",Float),("fan_pressure_pa",Float),("fan_efficiency",Float),("outdoor_air_m3_s",Float)],0),_=>return Err(invalid("Energy zone equipment design differs"))};
  bytes=add(bytes,add(tag.len(),add(unused,fields(parts,roles,n)?)?)?)?;c.row("energy_zone_equipment",bytes,n)?;
 }
```

Check the `D::Object` key type and how `📏️cells` fixtures count bytes before trusting the `unused` constant (bool = 8, finite float = 22).

## 1b. HVAC step 6: the kernel builds the unit

### Tests first

`E/🌡️zone_hvac/🧪️tests/🧫️fixtures/🐍️reference.py`: emit an `assignment` per case, then rerun it (rewrites `🔣️.json`; expected figures unchanged).

```python
SOURCES = {"Electric": "Electricity", "Gas": "NaturalGas", "HeatPump": "HeatPump"}


def assignment(kind, unit):
    heater, cooler = unit.get("heater"), unit.get("cooler")
    source, data = next(iter(heater["source"].items())) if heater else ("Electric", {})
    efficiency = data.get("efficiency", data.get("cop", 0.0))
    if kind == "Baseboard":
        design = {"Baseboard": {"source": SOURCES[source], "efficiency": efficiency}}
    else:
        fan = unit["fan"]
        design = {"ForcedAir": {"heating": heater is not None, "source": SOURCES[source], "efficiency": efficiency, "cooling": cooler is not None,
                                "cooling_cop": cooler["cop"] if cooler else 0.0, "sensible_heat_ratio": cooler["sensible_heat_ratio"] if cooler else 0.0,
                                "fan_flow_m3_s": fan["flow_m3_s"], "fan_pressure_pa": fan["pressure_rise_pa"], "fan_efficiency": fan["total_efficiency"], "outdoor_air_m3_s": unit["outdoor_air_m3_s"]}}
    return {"equipment_type": "Baseboard" if kind == "Baseboard" else "Ptac", "heating_capacity_w": heater["capacity_w"] if heater else 0.0, "cooling_capacity_w": cooler["capacity_w"] if cooler else 0.0, "design": design}
```

Row: add `"assignment": assignment(kind, unit)`.

`E/🌰️kernel/🧪️tests/🔬️unit/🦀️.rs`:

```rust
#[test]
fn the_unit_built_from_an_assignment_matches_the_independent_reference() {
    use crate::model::*;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🌡️zone_hvac/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let row = &case["assignment"];
        let assignment = ZoneEquipmentAssignment { id: EntityId(1), zone_id: EntityId(1), equipment_type: serde_json::from_value(row["equipment_type"].clone()).unwrap(), priority: 1, heating_capacity_w: row["heating_capacity_w"].as_f64().unwrap(), cooling_capacity_w: row["cooling_capacity_w"].as_f64().unwrap(), design: serde_json::from_value(row["design"].clone()).unwrap() };
        let expected: ZoneEquipment = serde_json::from_value(case["equipment"].clone()).unwrap();
        assert_eq!(super::zone_balance::zone_unit(&assignment), Some(expected), "{}", case["name"]);
    }
}

#[test]
fn a_gas_unit_heater_in_a_run_burns_gas_and_runs_its_fan() {
    use crate::model::*;
    use crate::schedule::ConstantSchedule;
    let mut model = crate::model::test_model_single_zone();
    model.ideal_loads.clear();
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(901), value: 20.0 });
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(902), value: 30.0 });
    model.thermostats[0].heating_setpoint_schedule_id = ScheduleId(901);
    model.thermostats[0].cooling_setpoint_schedule_id = ScheduleId(902);
    let design = ZoneEquipmentDesign::ForcedAir { heating: true, source: HeatSourceKind::NaturalGas, efficiency: 0.8, cooling: false, cooling_cop: 0.0, sensible_heat_ratio: 0.0, fan_flow_m3_s: 0.2, fan_pressure_pa: 300.0, fan_efficiency: 0.6, outdoor_air_m3_s: 0.0 };
    model.zone_equipment.push(ZoneEquipmentAssignment { id: EntityId(92), zone_id: EntityId(1), equipment_type: ZoneEquipmentType::UnitHeater, priority: 1, heating_capacity_w: 3000.0, cooling_capacity_w: 0.0, design });
    let pre = PrecomputedModel::build(&model, 60, 60);
    let mut weather = default_weather(10);
    weather.dry_bulb_c = -20.0;
    let mut state = SimulationKernel::initialize(&model, &pre, &weather);
    let config = SimulationConfig { schedules: model.schedules.clone(), ..Default::default() };
    for hour in 0..48 {
        SimulationKernel::advance_timestep(&model, &config, &pre, &mut state, &weather, &SimDate::new(2026, 1, 1), f64::from(hour % 24)).unwrap();
    }
    let delivered = state.zones.get(&EntityId(1)).unwrap().delivered;
    assert!(delivered.equipment_heating_w > 0.0 && delivered.fan_w > 0.0);
    assert_eq!(delivered.heating_electric_w, 0.0);
    assert!((delivered.heating_gas_w * 0.8 + delivered.fan_w - delivered.equipment_heating_w).abs() < 1e-6);
}
```

### `E/🌰️kernel/🧮️zone-balance/🦀️.rs`

Lines 143-147, replace the `let equipment = match … };` with `let equipment = zone_unit(assignment);`. Add at file end:

```rust
/// 🧰️ The unit a run simulates for an assignment; a fan coil without a forced-air design has no coils.
pub(super) fn zone_unit(assignment: &crate::model::ZoneEquipmentAssignment) -> Option<ZoneEquipment> {
    use crate::model::{HeatSourceKind, ZoneEquipmentDesign, ZoneEquipmentType};
    let source = |kind, efficiency| match kind {
        HeatSourceKind::Electricity => HeatSource::Electric { efficiency },
        HeatSourceKind::NaturalGas => HeatSource::Gas { efficiency },
        HeatSourceKind::HeatPump => HeatSource::HeatPump { cop: efficiency },
    };
    let capacity_w = assignment.heating_capacity_w;
    match assignment.design {
        ZoneEquipmentDesign::Baseboard { .. } if assignment.equipment_type == ZoneEquipmentType::FanCoil => None,
        ZoneEquipmentDesign::Baseboard { source: kind, efficiency } => Some(ZoneEquipment::Baseboard { heater: Heater { capacity_w, source: source(kind, efficiency) } }),
        ZoneEquipmentDesign::ForcedAir { heating, source: kind, efficiency, cooling, cooling_cop, sensible_heat_ratio, fan_flow_m3_s, fan_pressure_pa, fan_efficiency, outdoor_air_m3_s } => Some(ZoneEquipment::ForcedAir {
            heater: heating.then(|| Heater { capacity_w, source: source(kind, efficiency) }),
            cooler: cooling.then(|| DxCooler { capacity_w: assignment.cooling_capacity_w, cop: cooling_cop, sensible_heat_ratio }),
            fan: UnitFan { flow_m3_s: fan_flow_m3_s, pressure_rise_pa: fan_pressure_pa, total_efficiency: fan_efficiency },
            outdoor_air_m3_s,
        }),
    }
}
```

`E/🌰️kernel/🦀️.rs` 61: `use crate::zone_hvac::{DxCooler, HeatSource, Heater, UnitFan, ZoneEquipment, ZoneEquipmentRequest};`

### `E/🌰️kernel/🧾️coverage/🦀️.rs`

- Line 4: import `ZoneEquipmentDesign` too.
- Line 49: `row("zone_equipment", Approximated, &["zone_id", "design", "heating_capacity_w"], &["equipment_type"], &["priority", "cooling_capacity_w"]),`
- Replace the text rows `zone-equipment-cooling-capacity` and `zone-equipment-as-electric-baseboard`, add one:

```rust
    ("zone-equipment-cooling-capacity", "The unit has no cooling section; its cooling capacity is ignored.", "Das Gerät hat keinen Kühlteil; seine Kühlleistung wird ignoriert."),
    ("zone-equipment-as-baseboard", "The equipment is simulated as a convective baseboard with its heating capacity.", "Das Gerät wird als konvektive Sockelleistenheizung mit seiner Heizleistung simuliert."),
    ("zone-equipment-as-forced-air", "The equipment is simulated as a generic forced-air unit.", "Das Gerät wird als allgemeines Umluftgerät simuliert."),
```

- Lines 191-198 (cooling, inert, substituted; keep the priority lines):

```rust
    let forced = |unit: &&ZoneEquipmentAssignment| matches!(unit.design, ZoneEquipmentDesign::ForcedAir { .. });
    let faithful = |unit: &&ZoneEquipmentAssignment| match unit.equipment_type {
        ZoneEquipmentType::Baseboard => !forced(unit),
        ZoneEquipmentType::FanCoil | ZoneEquipmentType::Ptac | ZoneEquipmentType::VrfTerminal | ZoneEquipmentType::UnitHeater => forced(unit),
        ZoneEquipmentType::Radiant | ZoneEquipmentType::Erv | ZoneEquipmentType::WaterToAirHp => false,
    };
    let inert = |unit: &&ZoneEquipmentAssignment| unit.equipment_type == ZoneEquipmentType::FanCoil && !forced(unit);
    let cooling: Vec<String> = model.zone_equipment.iter().filter(|unit| unit.cooling_capacity_w > 0.0 && !matches!(unit.design, ZoneEquipmentDesign::ForcedAir { cooling: true, .. })).map(|unit| out.of_zone(unit.zone_id, unit.id)).collect();
    out.add("zone-equipment-cooling-capacity", "zone_equipment", Ignored, cooling);
    // priority lines unchanged
    let idle: Vec<String> = model.zone_equipment.iter().filter(inert).map(|unit| out.of_zone(unit.zone_id, unit.id)).collect();
    out.add("zone-equipment-fan-coil-inert", "zone_equipment", Ignored, idle);
    let plain: Vec<String> = model.zone_equipment.iter().filter(|unit| !faithful(unit) && !inert(unit) && !forced(unit)).map(|unit| out.of_zone(unit.zone_id, unit.id)).collect();
    out.add("zone-equipment-as-baseboard", "zone_equipment", Approximated, plain);
    let generic: Vec<String> = model.zone_equipment.iter().filter(|unit| !faithful(unit) && forced(unit)).map(|unit| out.of_zone(unit.zone_id, unit.id)).collect();
    out.add("zone-equipment-as-forced-air", "zone_equipment", Approximated, generic);
```

`E/🧾️results/📒️ledger/🦀️.rs` 212: `"zone-equipment-fan-coil-inert" | "zone-equipment-as-baseboard" | "zone-equipment-as-forced-air" | "air-loop" | "outdoor-air-system" => &[Heating, Cooling, Fans],`

### Coverage fixture (write before the code)

- Row 72 `design`: `{"ForcedAir":{"heating":true,"source":"Electricity","efficiency":1.0,"cooling":true,"cooling_cop":3.0,"sensible_heat_ratio":0.75,"fan_flow_m3_s":0.2,"fan_pressure_pa":300.0,"fan_efficiency":0.6,"outdoor_air_m3_s":0.0}}`. Rows 71, 92 keep the default.
- Add rows `{"id":93,"zone_id":2,"equipment_type":"Radiant","priority":2,"heating_capacity_w":500.0,"cooling_capacity_w":0.0,"design":<default>}` and `{"id":94,…"equipment_type":"Erv",…,"design":<row 72 design with "cooling":false,"cooling_cop":0.0,"sensible_heat_ratio":0.0>}`.
- Findings: cooling-capacity `["Office #71"]`; priority `["Store"]`; fan-coil-inert `["Office #71"]`; `zone-equipment-as-baseboard` `["Store #93"]`; new after it `{"code":"zone-equipment-as-forced-air","collection":"zone_equipment","level":"Approximated","entities":["Store #94"]}`.
- Probes: delete the `zone_equipment.heating_capacity_w` probe; `equipment_type`, `priority`, `cooling_capacity_w` stay. Delete the step 2 `without_effect` entry.

## 2. Publish sizing through the ledger image

The editor reads only the ledger image; `Results.sizing` never reaches it.

### Tests first

- `E/🧾️results/📒️ledger/🧪️tests/🦀️.rs`: in `plan()` add `sizing: Some(basis(law))` built from a new fixture key `sizing` (`heating`/`cooling` conditions, factors, per zone `[loadW, flowM3S]` pairs). New test: before any `record_sizing` every `ZoneFigures::sizing` is `None` and `sizing_basis` equals the plan's; after `record_sizing(0, …)` zone 0 is `Some`, zone 1 `None`; after both, values equal the fixture; `source.len() == Ledger::extent`.
- `E/🧪️sim/🧪️tests/🔬️unit/🦀️.rs` (beside line 823): drive `thermostatted_single_zone()`, assert `figures.sizing_basis.default_conditions`, and `figures.zones[0].sizing` equals `SizingManager`'s rows: `0.3 * A * 30 * 1.15` heating for the fixture's surface area `A`.

### `E/🧾️results/📒️ledger/🦀️.rs`

Types (next to `ZoneSpec`, all `Clone, Debug, PartialEq`; the small ones also `Copy`), as listed in the public names table.

- Constants: `const SIZED_AT: usize = 48;`, `const ZONE_SIZING_BYTES: usize = 4 * 8;`, `ZONE_SUMMARY_BYTES = 2 * SITE_PEAK_BYTES + 9 * 8 + ZONE_COUNTERS * 4 + ZONE_SIZING_BYTES`.
- `LedgerPlan`: add `pub sizing: Option<SizingBasis>,`; `from_model` (line 260) sets `sizing: None`.
- `extent`: add to `directory`:
  `+ 1 + plan.sizing.as_ref().map_or(0, |basis| 38 + basis.heating.name.len() + 38 + basis.cooling.name.len() + 17)`
- `admit`, after the approximations loop and before `let book`:

```rust
        bytes.push(u8::from(plan.sizing.is_some()));
        if let Some(basis) = &plan.sizing {
            for condition in [&basis.heating, &basis.cooling] {
                put_text(&mut bytes, &condition.name);
                bytes.extend_from_slice(&[condition.month, condition.day]);
                bytes.extend_from_slice(&condition.dry_bulb_max_c.to_le_bytes());
                bytes.extend_from_slice(&condition.daily_range_k.to_le_bytes());
                let (kind, value) = match condition.humidity {
                    DesignHumidity::Wetbulb(value) => (0u8, value),
                    DesignHumidity::Dewpoint(value) => (1, value),
                    DesignHumidity::Relative(value) => (2, value),
                };
                bytes.push(kind);
                bytes.extend_from_slice(&value.to_le_bytes());
                bytes.extend_from_slice(&condition.wind_speed_m_s.to_le_bytes());
                bytes.push(u8::from(condition.solar_model));
            }
            bytes.extend_from_slice(&basis.sizing_factor.to_le_bytes());
            bytes.extend_from_slice(&basis.safety_factor.to_le_bytes());
            bytes.push(u8::from(basis.default_conditions));
        }
```

- Writer (zones are sized in order):

```rust
    /// 📐️ Records the design loads of the next zone, in directory order.
    pub fn record_sizing(&mut self, zone: usize, sizing: ZoneSizing) {
        if zone >= self.zones.len() {
            return;
        }
        let at = self.offsets.zones + zone * ZONE_SUMMARY_BYTES + ZONE_SUMMARY_BYTES - ZONE_SIZING_BYTES;
        for (index, value) in [sizing.heating.load_w, sizing.heating.flow_m3_s, sizing.cooling.load_w, sizing.cooling.flow_m3_s].into_iter().enumerate() {
            self.set_f64(at + index * 8, value);
        }
        self.bytes[SIZED_AT..SIZED_AT + 4].copy_from_slice(&(zone as u32 + 1).to_le_bytes());
    }
```

### `E/🧾️results/📒️ledger/👁️view/🦀️.rs`

- `ZoneFigures`: add `pub sizing: Option<ZoneSizing>,`. `LedgerFigures`: add `pub sizing_basis: Option<SizingBasis>,`.
- `read`: before `cursor.offset = LEDGER_HEADER_BYTES;` add `cursor.offset = SIZED_AT; let sized = cursor.u32()? as usize;`.
- After the approximations loop, before `cursor.offset = cursor.u32()? as usize;`: `let sizing_basis = if cursor.u8()? != 0 { Some(cursor.basis()?) } else { None };`; `Cursor::basis` reads in the writer's order.
- Zone records: `.map(|spec|` becomes `.enumerate().map(|(index, spec)|`; after `hours_below_10c` read four f64 (always, to advance the cursor) and set `sizing: (index < sized).then_some(..)`. Read them into a local before building the struct.
- Add `sizing_basis` to the final `Self { … }`.

### `E/🧪️sim`

- `🔍️pipeline/🦀️.rs` `admit_ledger` (before `Ledger::admit`): `plan.sizing = Some(sizing_basis(&SizingConfig::default()));`, plus a free function mapping `SizingConfig` to `SizingBasis` (`crate::site::DesignDayHumidity::{Wetbulb, Dewpoint, RelativeHumidity}` -> `Wetbulb, Dewpoint, Relative`; `default_conditions: true`).
- Same file, new step:

```rust
    /// 📐️ Writes one zone's design loads into the ledger per call; `true` once all are written.
    pub(super) fn step_zone_sizing(&mut self) -> bool {
        let (Some(ledger), Some(tables)) = (self.ledger.as_mut(), self.final_sizing.as_ref()) else { return true };
        let Some([heating, cooling]) = tables.zone_loads.chunks_exact(2).nth(self.ledger_cursor) else {
            self.ledger_cursor = 0;
            return true;
        };
        let load = |row: &SizingResult| SizedLoad { load_w: row.design_load_w, flow_m3_s: row.design_flow_m3_s };
        ledger.record_sizing(self.ledger_cursor, ZoneSizing { heating: load(heating), cooling: load(cooling) });
        self.ledger_cursor += 1;
        false
    }
```

- `🏃️run/🦀️.rs` 97-108, replace the `Size` arm:

```rust
            EnergyJobStage::Size => {
                if let Some(builder) = self.sizing_builder.as_mut() {
                    if builder.fault().is_some() {
                        { return self.begin_fault(); }
                    }
                    if builder.is_complete(&self.model) {
                        self.final_sizing = self.sizing_builder.take().map(SizingBuilder::finish);
                    } else {
                        builder.step(&self.model);
                    }
                } else if self.step_zone_sizing() {
                    self.set_stage(context, EnergyJobStage::FinalizeSummaries);
                }
                EnergyRun::Yield
            }
```

- `🦀️.rs` 27-28: import `SizingResult`, `SizedLoad`, `SizingBasis`, `ZoneSizing`, `DesignCondition`, `DesignHumidity`.
- Checkpoint restore replays the job, so `♻️restore` needs no edit.

### Artifact

`A/✏️editor/📊️results/📑️report/🧪️tests/🦀️.rs` 14: add `sizing: None,` to the `LedgerPlan` literal.

## 3. Hours outside the setpoint band

An hour counts when the hourly mean air temperature is more than 0.2 K below the heating setpoint, or above the cooling setpoint (EnergyPlus default reporting tolerance). Zones without a thermostat count 0.

### Tests first

Ledger fixture: per zone add `"heatingSetpointC": 20, "coolingSetpointC": 26`; per expected zone add
`"belowHeatingSetpointHours"` = 8 (Office), 19 (Lager Süd) and `"aboveCoolingSetpointHours"` = 15, 16.
(Office air `18 + 0.25h`: below 19.8 for h 0-7, above 26.2 for h 33-47. Lager Süd `34 - 0.5h`: above for h 0-15, below for h 29-47.)

Extend `🐍️results-ledger-oracle.py` (ticket folder) as the independent count: add columns `below INT, above INT` to its `zone` table (`air < 20 - 0.2`, `air > 26 + 0.2`) and sum them.

`E/🧾️results/📒️ledger/🧪️tests/🦀️.rs`: in `run` set `heating_setpoint_c: zone["heatingSetpointC"].as_f64(), cooling_setpoint_c: zone["coolingSetpointC"].as_f64(),`; after line 129 assert both counters. Add:

```rust
#[test]
fn a_zone_without_setpoints_counts_no_hours_outside_them() {
    let mut law = law();
    for zone in law["zones"].as_array_mut().expect("zones") {
        zone.as_object_mut().expect("zone").retain(|key, _| !key.ends_with("SetpointC"));
    }
    let ledger = run(&law, 48);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("readable ledger");
    assert!(figures.zones.iter().all(|zone| zone.below_heating_setpoint_hours == 0 && zone.above_cooling_setpoint_hours == 0));
}
```

### Edits

| File | Where | Edit |
| --- | --- | --- |
| `E/🧾️results/📒️ledger/🦀️.rs` | 29 | add `/// 🌡️ How far the air may miss a setpoint before the hour counts.` `pub const SETPOINT_TOLERANCE_K: f64 = 0.2;` |
| same | `const ZONE_COUNTERS: usize = 7;` | `9` (size and extent follow) |
| same | `ZoneHour` | add `pub heating_setpoint_c: Option<f64>,` `pub cooling_setpoint_c: Option<f64>,` |
| same | `record_zone` counters, after `unmet_cooling_w > UNMET_THRESHOLD_W,` | `hour_values.heating_setpoint_c.is_some_and(\|setpoint\| hour_values.air_temperature_c < setpoint - SETPOINT_TOLERANCE_K),` `hour_values.cooling_setpoint_c.is_some_and(\|setpoint\| hour_values.air_temperature_c > setpoint + SETPOINT_TOLERANCE_K),` |
| `👁️view/🦀️.rs` | 76 | add `pub below_heating_setpoint_hours: u32,` `pub above_cooling_setpoint_hours: u32,` |
| same | 260, after `unmet_cooling_hours: cursor.u32()?,` | `below_heating_setpoint_hours: cursor.u32()?,` `above_cooling_setpoint_hours: cursor.u32()?,` |
| `E/🌰️kernel/⚙️config-and-state/🦀️.rs` | `ZoneState` after `unmet_cooling_w` (145) and `new` (178) | `pub heating_setpoint_c: Option<f64>,` `pub cooling_setpoint_c: Option<f64>,` / both `None` |
| `E/🌰️kernel/🧮️zone-balance/🦀️.rs` | 591, inside `if let Some(zone)=…` | before it `let loads=&self.zone_loads[work.zone_cursor];`; inside `zone.heating_setpoint_c=loads.controlled.then_some(loads.heating_setpoint_c);zone.cooling_setpoint_c=loads.controlled.then_some(loads.cooling_setpoint_c);` |
| `E/🧪️sim/🔍️pipeline/🦀️.rs` | 821, `record_zone_hour` | `heating_setpoint_c: state.heating_setpoint_c,` `cooling_setpoint_c: state.cooling_setpoint_c,` |

The image is rebuilt by replay, so restore needs no edit. The TS test `A/✏️editor/📊️results/🧪️tests/🟦️.ts` checks the surface format `ESF2`, not this layout.

### Artifact (editor, optional in the same change)

`A/✏️editor/📊️results/📑️report/🦀️.rs` 403-420 (`comfort_table`): two columns and the two fields in `hours`. `A/🚪️io/📤️export/📋️results-tables/🦀️.rs` 83 exports the resilience totals only; per-zone setpoint hours are not summed into `ResilienceMetrics`.

## Order and checks

1. 1a (engine + artifact together): model, kernel, sim crates, artifact snapshot, diff, sqlite, zone-equipment mutations.
2. 1b: zone-hvac, kernel, results.
3. 3, then 2 (both change `ZONE_SUMMARY_BYTES`): results, kernel, sim, editor report.

Equipment sizing rows (`SizingTables::equipment`, `volume * 50 W/m³`) are deliberately not published.
