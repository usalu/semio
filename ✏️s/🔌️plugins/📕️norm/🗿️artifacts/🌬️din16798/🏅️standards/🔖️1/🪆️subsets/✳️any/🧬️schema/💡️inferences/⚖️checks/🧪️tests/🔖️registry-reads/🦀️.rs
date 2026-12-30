//! 🔖️ Every table value of the norm stands once, in the registry: the program reads all rows and no check repeats one of their numbers.

use super::*;
use semio_s_plugin_norm_compliance::{NdpValue, annex_parameter_rows};
use std::collections::BTreeSet;

const PARTS: &str = include_str!("../../📜️annex-parameters-and-parts/🦀️.rs");
const ZONE: &str = include_str!("../../🏠️zone-evaluation/🦀️.rs");
const VENT: &str = include_str!("../../🌀️vent-and-envelope-evaluation/🦀️.rs");
const LOCAL: &str = include_str!("../../🌡️local-comfort/🦀️.rs");
const LOCAL_REPORT: &str = include_str!("../../🌡️local-comfort/🧾️report/🦀️.rs");
const HOURLY: &str = include_str!("../../⏱️hourly-comfort/🦀️.rs");
const HOURLY_REPORT: &str = include_str!("../../⏱️hourly-comfort/🧾️report/🦀️.rs");
const UNOCCUPIED: &str = include_str!("../../🌙️unoccupied-ventilation/🦀️.rs");
const UNOCCUPIED_REPORT: &str = include_str!("../../🌙️unoccupied-ventilation/🧾️report/🦀️.rs");

/// 📖️ Source, function, the registry rows it decides on and the equal numbers that mean something else there: unit factors, table axes, applicability ranges and the assumed winter clothing.
const READERS: [(&str, &str, &[&str], &[f64]); 42] = [
    (PARTS, "pmv_limit", &["1.pmv."], &[]),
    (PARTS, "ppd_limit", &["1.ppd."], &[]),
    (PARTS, "seasonal_design_temperatures", &["1.top."], &[]),
    (PARTS, "design_temperatures", &["1.top."], &[]),
    (PARTS, "seasonal_design_temperatures_for_zone", &["1.top."], &[]),
    (PARTS, "personal_fan_temperature_correction", &["1.fan-correction."], &[1.2]),
    (PARTS, "humidity_band", &["1.humidity."], &[]),
    (PARTS, "co2_above_outdoor_ppm", &["1.co2."], &[]),
    (PARTS, "illuminance_min_lx", &["1.illuminance."], &[]),
    (PARTS, "acoustic_limit_db", &["1.noise."], &[]),
    (PARTS, "acoustic_limit_for_room", &["1.noise."], &[]),
    (PARTS, "adaptive_running_mean_range_c", &["1.adaptive."], &[]),
    (PARTS, "adaptive_comfort_temperature_c", &["1.adaptive."], &[]),
    (PARTS, "adaptive_operative_bounds", &["1.adaptive."], &[]),
    (PARTS, "outdoor_air_per_person_l_s", &["1.outdoor-air."], &[]),
    (PARTS, "outdoor_air_per_area_l_s_m2", &["1.outdoor-air."], &[]),
    (PARTS, "required_outdoor_air_m3_h", &["1.outdoor-air."], &[]),
    (PARTS, "hygienic_outdoor_air_per_person_l_s", &["1.outdoor-air."], &[]),
    (PARTS, "hygienic_outdoor_air_minimum_m3_h", &["1.outdoor-air."], &[]),
    (PARTS, "predefined_office_rates", &["1.outdoor-air."], &[]),
    (PARTS, "residential_perceived_rates", &["1.outdoor-air."], &[]),
    (PARTS, "dwelling_rate", &["1.outdoor-air."], &[]),
    (PARTS, "residential_co2_above_outdoor_ppm", &["1.co2."], &[]),
    (PARTS, "required_outdoor_air_for_room", &["1.co2", "1.outdoor-air."], &[]),
    (PARTS, "required_outdoor_air_for_zone", &["1.co2", "1.outdoor-air."], &[]),
    (PARTS, "required_outdoor_air_for_method", &["1.co2", "1.outdoor-air."], &[]),
    (PARTS, "draught_limit_percent", &["1.draught.", "1.local."], &[]),
    (PARTS, "sfp_bound", &["3.sfp."], &[]),
    (PARTS, "duct_leakage_limit", &["3.duct."], &[0.001]),
    (ZONE, "check_zone_temperatures", &["1.top."], &[]),
    (ZONE, "check_zone_clothing_insulation", &["1.pmv.", "1.ppd.", "1.adaptive."], &[1.0]),
    (ZONE, "check_zone_air_quality", &["1.co2", "1.outdoor-air."], &[]),
    (ZONE, "check_zone_humidity", &["1.humidity."], &[]),
    (ZONE, "check_zone_light_noise_and_draught", &["1.illuminance.", "1.noise.", "1.draught."], &[]),
    (VENT, "evaluate_vent", &["1.outdoor-air.", "1.co2", "3."], &[]),
    (LOCAL, "german_local_comfort_design", &["1.local.", "1.draught."], &[]),
    (LOCAL_REPORT, "extend", &["1.local."], &[]),
    (HOURLY, "comfort_temperature_c", &["1.hourly."], &[]),
    (HOURLY, "hourly_comfort", &["1.hourly."], &[1.0]),
    (HOURLY_REPORT, "check", &["1.hourly."], &[1.0]),
    (UNOCCUPIED, "assess_unoccupied_airflow", &["1.unoccupied."], &[]),
    (UNOCCUPIED_REPORT, "check", &["1.unoccupied."], &[]),
];

/// ✂️ The braces of one function, from its name to the closing one.
fn body<'a>(source: &'a str, name: &str) -> &'a str {
    let start = [format!("fn {name}("), format!("fn {name}<")].iter().find_map(|head| source.find(head)).unwrap_or_else(|| panic!("no function {name}"));
    let mut depth = 0;
    for (offset, letter) in source[start..].char_indices() {
        match letter {
            '{' => depth += 1,
            '}' if depth == 1 => return &source[start..=start + offset],
            '}' => depth -= 1,
            _ => {}
        }
    }
    panic!("{name} does not end")
}

/// 🔢️ The decimal literals of a function outside its texts; an integer literal is never a quantity in Rust.
fn literals(code: &str) -> Vec<f64> {
    let outside: String = code.replace("\\\"", "").split('"').step_by(2).collect::<Vec<_>>().join(" ");
    outside.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_' || letter == '.'))
        .flat_map(|word| word.split("..")).filter(|word| word.starts_with(|letter: char| letter.is_ascii_digit()) && word.contains('.'))
        .filter_map(|word| word.trim_end_matches("_f64").replace('_', "").parse().ok()).collect()
}

fn numbers(prefix: &str) -> Vec<(&'static str, f64)> {
    annex_parameter_rows(&format!("ndp.en16798-{prefix}"), AnnexChoice::En).iter().flat_map(|row| {
        [row.active, row.other].into_iter().filter_map(|value| match value { NdpValue::Number(number) => Some((row.entry.id, number)), _ => None })
    }).collect()
}

#[test]
fn no_check_repeats_a_number_of_its_registry_rows() {
    assert_eq!(literals("fn f() { g(0.6_f64, 1.2, 3, \"4.5 {x}\", 0.0..=7.5) }"), [0.6, 1.2, 0.0, 7.5]);
    for (source, name, prefixes, meant) in READERS {
        let held: Vec<_> = prefixes.iter().flat_map(|prefix| numbers(prefix)).collect();
        assert!(!held.is_empty(), "{name}: no registry rows");
        for literal in literals(body(source, name)).into_iter().filter(|literal| *literal != 0.0 && !meant.contains(literal)) {
            let same: Vec<_> = held.iter().filter(|(_, number)| *number == literal).map(|(id, _)| *id).collect();
            assert!(same.is_empty(), "{name} writes {literal}, which {same:?} hold");
        }
    }
}

#[test]
fn every_table_row_is_read_by_the_program() {
    use ComfortCategory::{I, II, III, IV};
    let rooms = ["office", "meeting", "classroom", "retail", "corridor", "kitchen", "residential_living", "residential_bedroom"];
    let (_, reads) = record_ndp_reads(|| {
        for category in [I, II, III, IV] {
            part_1::pmv_limit(category);
            part_1::ppd_limit(category);
            part_1::outdoor_air_per_person_l_s(category);
            part_1::predefined_office_rates(category);
            part_1::adaptive_operative_bounds(20.0, category);
            german_local_comfort_design(category);
            for pollution in [PollutionClass::VeryLow, PollutionClass::Low, PollutionClass::NonLow] {
                part_1::outdoor_air_per_area_l_s_m2(category, pollution);
            }
            for annex in [AnnexChoice::En, AnnexChoice::De] {
                part_1::humidity_band(annex, category);
                part_1::co2_above_outdoor_ppm(annex, category);
                part_1::draught_limit_percent(annex, category);
                for room in rooms {
                    let usage = parse_usage(room);
                    part_1::seasonal_design_temperatures(annex, usage, category);
                    part_1::illuminance_min_lx(usage);
                    part_1::acoustic_limit_for_room(annex, room, category);
                    part_1::residential_co2_above_outdoor_ppm(room, category);
                    part_1::hygienic_outdoor_air_minimum_m3_h(1, usage);
                    for method in [VentMethod::Method1PerceivedAirQuality, VentMethod::Method3PredefinedRates] {
                        let _ = part_1::required_outdoor_air_for_room(annex, method, 1, 1.0, category, usage, PollutionClass::Low, room);
                    }
                }
            }
        }
        let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office();
        document.zones[0].comfort_model = "fixed_hvac_personal_fan".into();
        document.zones[0].t_op_summer_c = 27.0;
        for speed in [0.6, 0.9, 1.2] {
            document.zones[0].air_speed_m_s = speed;
            assert!(part_1::personal_fan_temperature_correction(AnnexChoice::De, &document.zones[0]).is_some(), "{speed}");
        }
        for class in 0..=7 {
            part_3::sfp_bound(class);
        }
        for class in ["ATC1", "ATC2", "ATC3", "ATC4", "ATC5", "ATC6"] {
            part_3::duct_leakage_limit(class, 100.0);
        }
        german_hourly_comfort_temperature_c(20.0);
        unoccupied_ventilation::assess_unoccupied_airflow(true, unoccupied_ventilation::AirflowEvidence::NonResidentialPurge { zone_volume_m3: 1.0, minutes_before_occupancy: 1.0 }, 1.0);
        unoccupied_ventilation::assess_unoccupied_airflow(true, unoccupied_ventilation::AirflowEvidence::NonResidentialSetback { room_area_m2: 1.0 }, 1.0);
    });
    let elsewhere = ["1.co2-emission.", "1.occupancy.", "1.unoccupied.residential-", "3.filter.", "3.heat-recovery.", "5-1.night-setback."].map(|table| format!("ndp.en16798-{table}"));
    let unread: BTreeSet<_> = annex_parameter_rows("ndp.en16798-", AnnexChoice::En).iter().map(|row| row.entry.id)
        .filter(|id| !reads.contains(id) && !elsewhere.iter().any(|table| id.starts_with(table.as_str()))).collect();
    assert_eq!(unread, BTreeSet::new(), "rows without a reader");
}
