//! 🛢️ Binds documented shell assessment evidence to the exact tank it describes.

use crate::tank_shell_coverage::{self, Roster, Section, Verdict};
use semio_s_artifact_norm_en1998_model::{En1998Tank, En1998TankShellAssessment};

/// 📊️ Owned section comparison retained for the inference report.
#[derive(Clone, Debug)]
pub struct SectionResult {
    pub id: String,
    pub elastic: Verdict,
    pub plastic: Verdict,
    pub elastic_demand_pa: f64,
    pub plastic_demand_pa: f64,
    pub elastic_limit_pa: Option<f64>,
    pub plastic_limit_pa: Option<f64>,
}

/// 📋️ Independent whole-shell decisions with their section results.
pub struct Assessment {
    pub complete: bool,
    pub elastic: Verdict,
    pub plastic: Verdict,
    pub governing_assessed_elastic: Option<String>,
    pub governing_assessed_plastic: Option<String>,
    pub sections: Vec<SectionResult>,
}

/// 🔗️ Assess a roster against the referenced tank's identity and wall height.
pub fn assess(tank: &En1998Tank, assessment: &En1998TankShellAssessment) -> Assessment {
    let rows = assessment.sections.iter().map(|row| Section {
        id: &row.id, bottom_m: row.bottom_m, top_m: row.top_m, source: &row.source, radius_m: row.radius_m,
        thickness_m: row.thickness_m, modulus_pa: row.modulus_pa, yield_pa: row.yield_pa,
        min_pressure_pa: row.min_pressure_pa, max_pressure_pa: row.max_pressure_pa, quality: &row.quality,
        elastic_demand_pa: row.elastic_demand_pa, plastic_demand_pa: row.plastic_demand_pa,
        elastic_coverage_source: &row.elastic_coverage_source,
    }).collect::<Vec<_>>();
    let result = tank_shell_coverage::assess(&Roster { tank_id: &assessment.tank_id, height_m: assessment.height_m, roster_source: &assessment.roster_source, sections: &rows });
    let matched = !assessment.id.trim().is_empty() && assessment.scope == "cylindrical-steel" && assessment.tank_id == tank.id && assessment.height_m == tank.height_m && assessment.sections.iter().all(|section| section.radius_m == tank.radius_m);
    let gate = |value| if matched { value } else { Verdict::Unverified };
    Assessment {
        complete: result.complete && matched,
        elastic: gate(result.elastic), plastic: gate(result.plastic),
        governing_assessed_elastic: if matched { result.governing_assessed_elastic.map(str::to_owned) } else { None },
        governing_assessed_plastic: if matched { result.governing_assessed_plastic.map(str::to_owned) } else { None },
        sections: result.sections.into_iter().map(|row| SectionResult { id: row.id.into(), elastic: gate(row.elastic), plastic: gate(row.plastic), elastic_demand_pa: row.elastic_demand_pa, plastic_demand_pa: row.plastic_demand_pa, elastic_limit_pa: row.elastic_limit_pa, plastic_limit_pa: row.plastic_limit_pa }).collect(),
    }
}
