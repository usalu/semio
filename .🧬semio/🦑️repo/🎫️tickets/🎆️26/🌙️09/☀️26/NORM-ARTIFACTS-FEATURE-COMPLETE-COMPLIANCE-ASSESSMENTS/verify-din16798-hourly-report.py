"""🌡️ Execute the production DIN hourly report against an isolated model facade."""

import subprocess
from pathlib import Path

ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
artifact = next(workspace.glob("✏️s/🔌️plugins/📕️norm/*/🌬️din16798/🏅*/🔖*/🪆*/✳*"))
module = artifact / "🧬️schema/💡️inferences/⚖️checks/⏱️hourly-comfort"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din16798-hourly-report.rs"
binary = source.with_suffix(".exe")
module_path = Path("../" * len(generated.relative_to(workspace).parts)) / module.relative_to(workspace)
source.write_text(r'''
extern crate self as semio_s_artifact_norm_din16798_model;
extern crate self as semio_s_plugin_norm_compliance;

pub struct ZoneDocument {
    pub id: String,
    pub usage_type: String,
    pub comfort_category: String,
    pub hourly_comfort: Option<Evidence>,
    pub local_thermal_comfort: Option<LocalEvidence>,
    pub comfort_model: String,
    pub clothing_clo: f64,
    pub metabolic_rate_met: f64,
}
pub struct Evidence {
    pub simulation_validation: String,
    pub test_reference_year: String,
    pub reference_point: String,
    pub temperature_stratified: bool,
    pub reference_height_m: f64,
    pub reference_height_justification: String,
    pub adjustable_clothing: bool,
    pub samples: Vec<Sample>,
}
#[derive(Clone, Copy)]
pub struct Sample {
    pub outdoor_mean_c: f64,
    pub operative_c: f64,
    pub occupied_fraction: f64,
}

pub struct LocalEvidence {
    pub occupied_zone_basis: String,
    pub head_air_temperature_c: Option<f64>,
    pub ankle_air_temperature_c: Option<f64>,
    pub floor_surface_temperature_c: Option<f64>,
    pub warm_ceiling_asymmetry_k: Option<f64>,
    pub cool_wall_asymmetry_k: Option<f64>,
    pub cool_ceiling_asymmetry_k: Option<f64>,
    pub warm_wall_asymmetry_k: Option<f64>,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum ComfortCategory { I, II, III, IV }
#[derive(PartialEq)]
enum ComfortModel { FixedHvac, Adaptive }
impl ComfortModel {
    fn parse(value: &str) -> Self {
        match value { "adaptive" => Self::Adaptive, _ => Self::FixedHvac }
    }
}

pub enum AnnexChoice { De }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckStatus { Pass, Fail, UnverifiedBasis }
pub struct ClauseId;
impl ClauseId { pub fn new(_: &str, _: &str, _: &str) -> Self { Self } }
pub struct CheckResult { pub status: CheckStatus, pub explanation: (String, String) }
impl CheckResult {
    pub fn assess(id: String, _: &str, _: ClauseId, subject: String, _: (String, String)) -> Self {
        assert!(id.starts_with("din16798-1."));
        assert!(subject.starts_with("zones[id=room]."));
        Self { status: CheckStatus::UnverifiedBasis, explanation: Default::default() }
    }
    pub fn annex(self, _: AnnexChoice) -> Self { self }
    pub fn status(mut self, status: CheckStatus) -> Self { self.status = status; self }
    pub fn explanation(mut self, text: (String, String)) -> Self { self.explanation = text; self }
    pub fn build(self) -> Self { self }
}

#[path = "HOURLY_DIRECTORY/🦀️.rs"] mod hourly_comfort;
#[path = "HOURLY_DIRECTORY/🧾️report/🦀️.rs"] mod report;
#[path = "HOURLY_DIRECTORY/../🌡️local-comfort/📐️scope/🦀️.rs"] mod scope;
use scope::german_category_ii_room;
#[path = "HOURLY_DIRECTORY/../🌡️local-comfort/🦀️.rs"] mod local_comfort;
#[path = "HOURLY_DIRECTORY/../🌡️local-comfort/🧾️report/🦀️.rs"] mod local_report;
pub fn loc(en: impl Into<String>, de: impl Into<String>) -> (String, String) { (en.into(), de.into()) }
pub fn zone_subject(_: &ZoneDocument, path: String) -> String { path }

fn main() {
    use CheckStatus::*;
    let comfortable = Sample { outdoor_mean_c: 24.0, operative_c: 24.0, occupied_fraction: 1.0 };
    let mut zone = ZoneDocument { id: "room".into(), usage_type: "office".into(), comfort_category: "II".into(), clothing_clo: 0.7, metabolic_rate_met: 1.2, hourly_comfort: None, local_thermal_comfort: None,
        comfort_model: "fixed_hvac".into() };
    assert_eq!(report::check(&zone).status, UnverifiedBasis);
    zone.hourly_comfort = Some(Evidence {
        simulation_validation: "Validated annual example".into(), test_reference_year: "DWD example".into(),
        reference_point: "Room centroid".into(), temperature_stratified: true, reference_height_m: 0.60,
        reference_height_justification: String::new(), adjustable_clothing: true,
        samples: vec![comfortable; 8760],
    });
    let outcome = report::check(&zone);
    assert_eq!(outcome.status, Pass);
    assert!(outcome.explanation.0.contains("Cold: 0.00 h"));
    assert!(outcome.explanation.1.contains("Zu warm: 0.00 h"));
    zone.comfort_category = "not-a-category".into();
    assert_eq!(report::check(&zone).status, UnverifiedBasis);
    zone.comfort_category = "II".into();
    let sample = &mut zone.hourly_comfort.as_mut().unwrap().samples[0];
    sample.operative_c = 28.1;
    assert_eq!(report::check(&zone).status, Fail);
    zone.hourly_comfort.as_mut().unwrap().samples[0].occupied_fraction = 0.0;
    assert_eq!(report::check(&zone).status, Pass);
    zone.hourly_comfort.as_mut().unwrap().reference_height_m = 0.80;
    assert_eq!(report::check(&zone).status, UnverifiedBasis);
    zone.hourly_comfort.as_mut().unwrap().reference_height_justification = "Planning reference point".into();
    assert_eq!(report::check(&zone).status, Pass);
    zone.usage_type = "residential".into();
    assert_eq!(report::check(&zone).status, UnverifiedBasis);
    zone.usage_type = "office".into();
    zone.hourly_comfort.as_mut().unwrap().samples.pop();
    assert_eq!(report::check(&zone).status, UnverifiedBasis);

    let local_statuses = |zone: &ZoneDocument| {
        let mut results = Vec::new();
        local_report::extend(zone, &mut results);
        results.into_iter().map(|result| result.status).collect::<Vec<_>>()
    };
    assert_eq!(local_statuses(&zone), [UnverifiedBasis; 6]);
    zone.local_thermal_comfort = Some(LocalEvidence {
        occupied_zone_basis: "Example design point".into(),
        head_air_temperature_c: Some(23.0), ankle_air_temperature_c: Some(20.0),
        floor_surface_temperature_c: Some(19.0), warm_ceiling_asymmetry_k: Some(5.0),
        cool_wall_asymmetry_k: Some(9.9), cool_ceiling_asymmetry_k: None,
        warm_wall_asymmetry_k: Some(-1.0),
    });
    assert_eq!(local_statuses(&zone), [Pass, Pass, Fail, Pass, UnverifiedBasis, UnverifiedBasis]);
    zone.comfort_category = "unknown".into();
    assert_eq!(local_statuses(&zone), [UnverifiedBasis; 6]);
}
'''.replace("HOURLY_DIRECTORY", module_path.as_posix()), encoding="utf-8")
subprocess.run(
    ["repo", "tools", "exec", "--light", "rustc", "--", "--edition", "2024",
     str(source), "-o", str(binary)], check=True, cwd=workspace,
)
subprocess.run([binary], check=True)
print("DIN hourly and local comfort reports confirmed evidence gating, localized outcomes, and independent criterion status.")
