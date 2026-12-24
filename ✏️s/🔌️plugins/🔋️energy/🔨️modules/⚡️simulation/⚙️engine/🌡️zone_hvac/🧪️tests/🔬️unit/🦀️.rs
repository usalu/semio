use super::*;

fn unit(outdoor_air_m3_s: f64) -> ZoneEquipment {
    let heater = Heater { capacity_w: 3000.0, source: HeatSource::Gas { efficiency: 0.8 } };
    let cooler = DxCooler { capacity_w: 4000.0, cop: 3.0, sensible_heat_ratio: 0.75 };
    ZoneEquipment::ForcedAir { heater: Some(heater), cooler: Some(cooler), fan: UnitFan { flow_m3_s: 0.2, pressure_rise_pa: 300.0, total_efficiency: 0.6 }, outdoor_air_m3_s }
}

#[test]
fn heating_conserves_coil_fan_and_outdoor_air_energy() {
    for load in [500.0, 2000.0, 9000.0] {
        let out = unit(0.05).simulate(&ZoneEquipmentRequest { zone_temperature_c: 20.0, outdoor_temperature_c: -5.0, heating_load_w: load, cooling_load_w: 0.0 });
        assert!((out.delivered_heating_w - (out.heating_coil_w + out.fan_w - out.outdoor_air_loss_w)).abs() < 1e-9);
        assert!(out.delivered_heating_w <= load + 1e-9 && out.part_load_ratio <= 1.0);
        assert!((out.gas_w * 0.8 - out.heating_coil_w).abs() < 1e-9);
        assert_eq!((out.electric_heating_w, out.compressor_w), (0.0, 0.0));
    }
}

#[test]
fn cooling_conserves_sensible_coil_fan_and_outdoor_air_energy() {
    for load in [500.0, 2000.0, 9000.0] {
        let out = unit(0.05).simulate(&ZoneEquipmentRequest { zone_temperature_c: 26.0, outdoor_temperature_c: 32.0, heating_load_w: 0.0, cooling_load_w: load });
        assert!((out.delivered_cooling_w - (out.cooling_coil_sensible_w - out.fan_w + out.outdoor_air_loss_w)).abs() < 1e-9);
        assert!(out.delivered_cooling_w <= load + 1e-9 && out.outdoor_air_loss_w < 0.0);
        assert!((out.compressor_w * 3.0 * 0.75 - out.cooling_coil_sensible_w).abs() < 1e-9);
        assert_eq!(out.gas_w, 0.0);
    }
}

#[test]
fn an_idle_unit_consumes_nothing() {
    let out = unit(0.05).simulate(&ZoneEquipmentRequest { zone_temperature_c: 22.0, outdoor_temperature_c: 10.0, heating_load_w: 0.0, cooling_load_w: 0.0 });
    assert_eq!(out, ZoneEquipmentOutput::default());
}
