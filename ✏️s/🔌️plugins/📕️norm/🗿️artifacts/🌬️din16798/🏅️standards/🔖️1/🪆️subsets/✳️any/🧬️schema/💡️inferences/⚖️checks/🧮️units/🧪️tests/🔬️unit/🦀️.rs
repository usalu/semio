//! 🔍️ Declared reads: an edit re-runs only the units that declare the edited path, so every unit has to name each document value its rows depend on.

use super::*;
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, EnvelopePressureTestEvidence, MechanicalCooling, SiteWindEvidence, SteadyPressureEvidence, SteadyPressurePath, SteadyPressurePathKind};
use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, read_hash_of, CancelToken, SharedEvaluation};
use std::collections::BTreeSet;

type Edit = fn(&mut Din16798Snapshot);

/// ✏️ One edit of every document-wide value and of the rows other units look at, by its document path.
const EDITS: [(&str, Edit); 25] = [
    ("annex", |d| d.annex = if d.annex == AnnexChoice::De { AnnexChoice::En } else { AnnexChoice::De }),
    ("thetaRmC", |d| d.theta_rm_c = 21.0),
    ("outdoorCo2Ppm", |d| d.outdoor_co2_ppm = 620.0),
    ("envelopeN50HInv", |d| d.envelope_n50_h_inv = 3.3),
    ("envelopeVolumeM3", |d| d.envelope_volume_m3 = 777.0),
    ("cellarAreaM2", |d| d.cellar_area_m2 = 33.0),
    ("cellarVentilationM3H", |d| d.cellar_ventilation_m3_h = 44.0),
    ("nightSetbackK", |d| d.night_setback_k = 2.5),
    ("envelopePressureTest", |d| d.envelope_pressure_test = None),
    ("siteWind", |d| d.site_wind = None),
    ("steadyPressure", |d| d.steady_pressure = None),
    ("zones.0.id", |d| d.zones[0].id = d.zones[1].id.clone()),
    ("zones.0.usageType", |d| d.zones[0].usage_type = "classroom".into()),
    ("zones.0.comfortCategory", |d| d.zones[0].comfort_category = "I".into()),
    ("zones.0.floorAreaM2", |d| d.zones[0].floor_area_m2 = 321.0),
    ("zones.0.ventSystemId", |d| d.zones[0].vent_system_id = d.vent_systems[1].id.clone()),
    ("zones.1.usageType", |d| d.zones[1].usage_type = "classroom".into()),
    ("zones.1.occupants", |d| d.zones[1].occupants = 41),
    ("zones", |d| d.zones.clear()),
    ("ventSystems.0.id", |d| d.vent_systems[0].id = d.vent_systems[1].id.clone()),
    ("ventSystems.0.systemType", |d| d.vent_systems[0].system_type = "natural".into()),
    ("ventSystems.0.name", |d| d.vent_systems[0].name = "Renamed".into()),
    ("ventSystems.1.id", |d| d.vent_systems[1].id = d.vent_systems[0].id.clone()),
    ("ventSystems.1.designAirflowM3H", |d| d.vent_systems[1].design_airflow_m3_h = 12.0),
    ("ventSystems", |d| d.vent_systems.clear()),
];

/// 🏢️ Two rooms on two systems with every document-wide record filled in and the ventilation effectiveness of the office, which no dwelling can use.
fn recorded(annex: AnnexChoice, comfort_model: &str) -> Din16798Snapshot {
    let mut document = Din16798Snapshot { annex, ..Din16798Snapshot::noncompliant_office() };
    let flat = Din16798Snapshot::residential_method3();
    document.zones.extend(flat.zones);
    document.vent_systems.extend(flat.vent_systems);
    for zone in &mut document.zones {
        zone.comfort_model = comfort_model.into();
        zone.mechanical_cooling = MechanicalCooling::Absent;
    }
    document.zones[0].ventilation_effectiveness = Some(0.5);
    document.zones[0].ventilation_effectiveness_reference = Some("commissioning report".into());
    let path = |id: &str, wind_pressure_coefficient| SteadyPressurePath { id: id.into(), kind: SteadyPressurePathKind::EnvelopeLeakage, height_m: 1.0, wind_pressure_coefficient, flow_coefficient_m3_h_pa_n: 30.0, pressure_exponent: 0.67, reference: "test".into() };
    document.envelope_pressure_test = Some(EnvelopePressureTestEvidence { permeability_m3_h_m2: 3.0, reference_area_m2: 400.0, reference_pressure_pa: 50.0, pressure_exponent: 0.67, test_reference: "blower door".into() });
    document.site_wind = Some(SiteWindEvidence { reference_wind_speed_mps: 4.0, site_roughness_factor: 1.0, site_topography_factor: 1.0, meteorological_roughness_factor: 1.0, meteorological_topography_factor: 1.0, weather_reference: "weather".into(), exposure_reference: "survey".into() });
    document.steady_pressure = Some(SteadyPressureEvidence {
        zone_id: document.zones[0].id.clone(), reference_temperature_k: 293.15, reference_density_kg_m3: 1.2, outside_temperature_k: 278.15, inside_temperature_k: 293.15, supply_kg_h: 120.0, extract_kg_h: 110.0,
        paths: vec![path("windward", 0.5), path("leeward", -0.3)], condition_reference: "winter".into(), site_wind_weather_reference: "weather".into(),
    });
    document
}

/// 🧮️ A unit whose declared reads leave out a value keeps its old rows when that value changes, because the editor compares the hash of the declared reads only; every edit moves at least one unit, so none of them is idle.
#[test]
fn every_unit_declares_the_document_choices_it_reads() {
    let (mut undeclared, mut moved) = (BTreeSet::new(), BTreeSet::new());
    for document in [recorded(AnnexChoice::De, "fixed_hvac"), recorded(AnnexChoice::En, "fixed_hvac"), recorded(AnnexChoice::De, "adaptive"), recorded(AnnexChoice::En, "adaptive")] {
        for unit in Din16798Units::units(&document) {
            let rows = unit.execute(&document);
            for (path, edit) in EDITS {
                let mut changed = document.clone();
                edit(&mut changed);
                if unit.execute(&changed) != rows {
                    moved.insert(path);
                    if read_hash_of(&changed, &unit.reads) == read_hash_of(&document, &unit.reads) {
                        undeclared.insert(format!("{:?} reads {path}", unit.id));
                    }
                }
            }
        }
    }
    assert!(undeclared.is_empty(), "{undeclared:#?}");
    let idle: Vec<_> = EDITS.iter().map(|(path, _)| *path).filter(|path| !moved.contains(path)).collect();
    assert!(idle.is_empty(), "no unit reads {idle:?}");
}

/// 🆔️ The outdoor air at the diffusers counts only while exactly one system carries the id a room names: when a second system takes that id, the failing capacity of the first becomes open, in the retained rows of the editor as in the full evaluation.
#[test]
fn a_second_system_with_the_same_id_reopens_the_capacity_of_the_first() {
    let mut document = Din16798Snapshot::compliant_office();
    document.zones[0].ventilation_effectiveness = Some(0.5);
    document.zones[0].ventilation_effectiveness_reference = Some("commissioning report".into());
    let mut second = document.vent_systems[0].clone();
    second.id = "vent-second".into();
    document.vent_systems.push(second);
    let first = document.vent_systems[0].id.clone();
    let capacity = |report: &CheckReport| report.checks.iter().find(|row| row.id == format!("din16798-3.capacity.{first}")).expect("capacity row").status;
    let editor = SharedEvaluation::<Din16798Units>::new(document.clone());
    let before = editor.report_for(&document, &CancelToken::never());
    assert_eq!(*before, evaluate_units::<Din16798Units>(&document));
    assert_eq!(capacity(&before), CheckStatus::Fail);
    document.vent_systems[1].id = first.clone();
    let after = editor.report_for(&document, &CancelToken::never());
    assert_eq!(*after, evaluate_units::<Din16798Units>(&document));
    assert_eq!(capacity(&after), CheckStatus::UnverifiedBasis);
}
