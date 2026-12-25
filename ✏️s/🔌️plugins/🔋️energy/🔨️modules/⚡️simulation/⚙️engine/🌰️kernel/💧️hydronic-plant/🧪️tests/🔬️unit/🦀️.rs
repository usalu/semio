use super::*;
use crate::zone_hvac::{HeatSource, UnitFan, ZoneEquipmentRequest};

#[derive(Deserialize)]
struct Fixture {
    loops: Vec<LoopCase>,
    coils: Vec<CoilCase>,
    findings: FindingCase,
}

#[derive(Deserialize)]
struct LoopCase {
    name: String,
    config: PlantLoopConfig,
    pump: LoopPump,
    equipment: Vec<PlantEquipment>,
    outdoor_c: f64,
    load_w: f64,
    expected: Expected,
}

#[derive(Deserialize)]
struct Expected {
    capacity_w: f64,
    served_w: f64,
    unmet_w: f64,
    mass_flow_kg_s: f64,
    pump_w: f64,
    units: Vec<[f64; 3]>,
}

#[derive(Deserialize)]
struct CoilCase {
    name: String,
    heating_capacity_w: f64,
    cooling_capacity_w: f64,
    sensible_heat_ratio: f64,
    fan: [f64; 3],
    outdoor_air_m3_s: f64,
    request: ZoneEquipmentRequest,
    heating_available_w: Option<f64>,
    cooling_available_w: Option<f64>,
    expected: [f64; 4],
}

#[derive(Deserialize)]
struct FindingCase {
    loops: Vec<PlantLoopConfig>,
    equipment: Vec<PlantEquipment>,
    pumps: Vec<LoopPump>,
    connections: Vec<PlantConnection>,
    expected: Vec<(String, Vec<String>)>,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture")
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!((actual - expected).abs() <= 1e-9 * expected.abs().max(1.0), "{what}: {actual} != {expected}");
}

#[test]
fn loops_match_the_independent_oracle() {
    for case in fixture().loops {
        let pumps = [case.pump];
        let plant = LoopPlant::resolve(&case.config, &pumps, &case.equipment).expect(&case.name);
        let output = plant.step(case.load_w, case.outdoor_c);
        let expected = case.expected;
        close(plant.capacity_w(case.outdoor_c), expected.capacity_w, &case.name);
        close(output.served_w, expected.served_w, &case.name);
        close(output.unmet_w, expected.unmet_w, &case.name);
        close(output.mass_flow_kg_s, expected.mass_flow_kg_s, &case.name);
        close(output.pump_w, expected.pump_w, &case.name);
        assert_eq!(output.units.len(), expected.units.len(), "{}", case.name);
        for (unit, [load_w, part_load_ratio, input_w]) in output.units.iter().zip(expected.units) {
            close(unit.load_w, load_w, &case.name);
            close(unit.part_load_ratio, part_load_ratio, &case.name);
            close(unit.input_w, input_w, &case.name);
        }
        let booked: f64 = output.purchases(case.config.loop_type).map(|purchase| purchase.2).sum();
        close(booked, output.pump_w + output.units.iter().map(|unit| unit.input_w).sum::<f64>(), &case.name);
    }
}

#[test]
fn connected_coils_draw_from_the_loop() {
    for case in fixture().coils {
        let [flow_m3_s, pressure_rise_pa, total_efficiency] = case.fan;
        let unit = ZoneEquipment::ForcedAir {
            heater: Some(Heater { capacity_w: case.heating_capacity_w, source: HeatSource::Electric { efficiency: 1.0 } }),
            cooler: Some(DxCooler { capacity_w: case.cooling_capacity_w, cop: 3.0, sensible_heat_ratio: case.sensible_heat_ratio }),
            fan: UnitFan { flow_m3_s, pressure_rise_pa, total_efficiency },
            outdoor_air_m3_s: case.outdoor_air_m3_s,
        };
        let connected = connect(unit, case.heating_available_w, case.cooling_available_w);
        let mut output = connected.simulate(&case.request);
        let (heating, cooling) = draw(&connected, &mut output, case.heating_available_w.is_some(), case.cooling_available_w.is_some());
        let [drawn_heating, drawn_cooling, delivered_heating, delivered_cooling] = case.expected;
        close(heating, drawn_heating, &case.name);
        close(cooling, drawn_cooling, &case.name);
        close(output.delivered_heating_w, delivered_heating, &case.name);
        close(output.delivered_cooling_w, delivered_cooling, &case.name);
        assert_eq!(output.electric_heating_w + output.compressor_w + output.gas_w, 0.0, "{}", case.name);
    }
}

#[test]
fn loop_loads_average_over_balance_steps() {
    let mut loads = LoopLoads::new(1);
    for load_w in [1000.0, 3000.0] {
        loads.add(0, load_w);
        close(loads.remaining_w(0, 4000.0), 4000.0 - load_w, "remaining");
        loads.close_step();
    }
    close(loads.mean_w(0), 2000.0, "mean");
}

#[test]
fn findings_and_texts_in_both_languages() {
    let case = fixture().findings;
    let findings = plant_findings(&case.loops, &case.equipment, &case.pumps, &case.connections, &[]);
    let actual: Vec<(String, Vec<String>)> = findings.into_iter().map(|finding| (finding.code, finding.entities)).collect();
    assert_eq!(actual, case.expected);
    for (code, _, _) in PLANT_TEXTS {
        assert!(plant_text(code, "en").is_some() && plant_text(code, "de").is_some());
        assert!(plant_text(code, "").is_none());
    }
}
