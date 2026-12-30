//! 🧬️ EN 1998 artifact schema — mirrors the snapshot subject.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1998_model::{StatedZero, En1998Accelerogram, En1998Assessment, En1998Bearing, En1998Bridge, En1998Building, En1998Diaphragm, En1998CriticalRegion, En1998Foundation, En1998IsolationSystem, En1998Joint, En1998Member, En1998Pier, En1998PierBase, En1998Placement, En1998RetainingWall, En1998Silo, En1998Site, En1998Slope, En1998Snapshot, En1998SoilLayer, En1998Tank, En1998TankShellAssessment, En1998TieBeam, En1998Tower, MemberKind};
use framework_schema::ArtifactSchema;
use semio_s_plugin_norm_compliance::design_case::CaseRow;

//#region 🔖️Artifact
#[derive(Clone, Debug, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.norm-eurocode-ground.en1998")]
pub struct En1998Artifact {
    #[state(artifact)]
    pub annex: AnnexChoice,
    #[state(artifact)]
    pub site: En1998Site,
    #[state(artifact)]
    pub buildings: Vec<En1998Building>,
    #[state(artifact)]
    pub bridges: Vec<En1998Bridge>,
    #[state(artifact)]
    pub assessments: Vec<En1998Assessment>,
    #[state(artifact)]
    pub silos: Vec<En1998Silo>,
    #[state(artifact)]
    pub tanks: Vec<En1998Tank>,
    #[state(artifact)]
    pub foundations: Vec<En1998Foundation>,
    #[state(artifact)]
    pub retaining_walls: Vec<En1998RetainingWall>,
    #[state(artifact)]
    pub towers: Vec<En1998Tower>,
    #[state(artifact)]
    pub soil_layers: Vec<En1998SoilLayer>,
    #[state(artifact)]
    pub diaphragms: Vec<En1998Diaphragm>,
    #[state(artifact)]
    pub accelerograms: Vec<En1998Accelerogram>,
    #[state(artifact)]
    pub piers: Vec<En1998Pier>,
    #[state(artifact)]
    pub bearings: Vec<En1998Bearing>,
    #[state(artifact)]
    pub joints: Vec<En1998Joint>,
    #[state(artifact)]
    pub placements: Vec<En1998Placement>,
    #[state(artifact)]
    pub tie_beams: Vec<En1998TieBeam>,
    #[state(artifact)]
    pub slopes: Vec<En1998Slope>,
    #[state(artifact)]
    pub isolation_systems: Vec<En1998IsolationSystem>,
    #[state(artifact)]
    pub pier_bases: Vec<En1998PierBase>,
    #[state(artifact)]
    pub critical_regions: Vec<En1998CriticalRegion>,
    #[dsl(table)]
    #[state(artifact)]
    pub cases: Vec<CaseRow>,
    #[dsl(table)]
    #[state(artifact)]
    pub tank_shell_assessments: Vec<En1998TankShellAssessment>,
    #[state(artifact)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stated_zeros: Option<Vec<StatedZero>>,
}
//#endregion 🔖️Artifact

impl En1998Artifact {
    pub fn to_snapshot(&self) -> semio_s_artifact_norm_en1998_model::En1998Snapshot {
        semio_s_artifact_norm_en1998_model::En1998Snapshot {
            annex: self.annex.clone(),
            site: self.site.clone(),
            buildings: self.buildings.clone(),
            bridges: self.bridges.clone(),
            assessments: self.assessments.clone(),
            silos: self.silos.clone(),
            tanks: self.tanks.clone(),
            tank_shell_assessments: self.tank_shell_assessments.clone(),
            stated_zeros: self.stated_zeros.clone(),
            foundations: self.foundations.clone(),
            retaining_walls: self.retaining_walls.clone(),
            towers: self.towers.clone(),
            soil_layers: self.soil_layers.clone(),
            diaphragms: self.diaphragms.clone(),
            accelerograms: self.accelerograms.clone(),
            piers: self.piers.clone(),
            bearings: self.bearings.clone(),
            joints: self.joints.clone(),
            tie_beams: self.tie_beams.clone(),
            slopes: self.slopes.clone(),
            isolation_systems: self.isolation_systems.clone(),
            pier_bases: self.pier_bases.clone(),
            critical_regions: self.critical_regions.clone(),
            cases: self.cases.clone(),
            placements: self.placements.clone(),
        }
    }

    pub fn from_snapshot(snapshot: semio_s_artifact_norm_en1998_model::En1998Snapshot) -> Self {
        Self {
            annex: snapshot.annex,
            site: snapshot.site,
            buildings: snapshot.buildings,
            bridges: snapshot.bridges,
            assessments: snapshot.assessments,
            silos: snapshot.silos,
            tanks: snapshot.tanks,
            tank_shell_assessments: snapshot.tank_shell_assessments,
            stated_zeros: snapshot.stated_zeros,
            foundations: snapshot.foundations,
            retaining_walls: snapshot.retaining_walls,
            towers: snapshot.towers,
            soil_layers: snapshot.soil_layers,
            diaphragms: snapshot.diaphragms,
            accelerograms: snapshot.accelerograms,
            piers: snapshot.piers,
            bearings: snapshot.bearings,
            joints: snapshot.joints,
            tie_beams: snapshot.tie_beams,
            slopes: snapshot.slopes,
            isolation_systems: snapshot.isolation_systems,
            pier_bases: snapshot.pier_bases,
            critical_regions: snapshot.critical_regions,
            cases: snapshot.cases,
            placements: snapshot.placements,
        }
    }

}

impl Default for En1998Artifact {
    fn default() -> Self {
        Self::from_snapshot(semio_s_artifact_norm_en1998_model::En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De))
    }
}

// Re-export formula modules (kept below for evaluate).

use semio_s_plugin_norm_compliance::AnnexChoice;

#[cfg(any(test, feature = "oracle-wiring"))]
#[path = "🧪️tests/🎯️oracle-wiring/🦀️.rs"]
pub mod oracle_wiring;

pub use semio_s_artifact_norm_en1998_schema_formulas::horizontal;
pub use semio_s_artifact_norm_en1998_schema_formulas_catalogue as case_catalogue;

#[path = "🌉️bridge/🦀️.rs"]
pub mod bridge;

#[path = "🛢️tank/🦀️.rs"]
pub mod tank;

#[path = "🗼️tower/🦀️.rs"]
pub mod tower;

#[path = "🧱️wall-plan/🦀️.rs"]
pub mod wall_plan;

#[path = "🕳️inputs/🦀️.rs"]
pub mod inputs;

#[path = "🔩️joints/🦀️.rs"]
pub mod joints;

#[path = "🪨️cracked-stiffness/🦀️.rs"]
pub mod cracked_stiffness;

#[path = "🎼️building-effects/🦀️.rs"]
pub mod building_effects;

pub use semio_s_artifact_norm_en1998_schema_formulas::{critical_region, isolation, lateral_effects, liquefaction_hazard, na_de, part_1, part_2, part_3, part_3_state, part_4, part_5, part_6, soil_structure};
pub use semio_s_artifact_norm_en1998_schema_formulas::{tank_shell, tank_shell_coverage, tank_shell_model};
pub use semio_s_artifact_norm_en1998_schema_formulas::retrofit;

/// 🇪️🇺️ Resolved seismic-action model.
#[derive(Clone, Debug, PartialEq)]
pub enum AnnexParams {
    De { s_ap_r: f64, combo: na_de::GroundCombo },
    En { a_gr: f64, ground: char, spectrum_type1: bool },
}

impl AnnexParams {
    pub fn choice(&self) -> AnnexChoice {
        match self { Self::De { .. } => AnnexChoice::De, Self::En { .. } => AnnexChoice::En }
    }

    pub fn ground_params(&self) -> (f64, f64, f64, f64, f64) {
        match self {
            Self::De { s_ap_r, combo } => {
                let (s, tb, tc, td) = combo.spectrum_params();
                (na_de::a_gr_from_s_ap_r(*s_ap_r), s, tb, tc, td)
            }
            Self::En { a_gr, ground, spectrum_type1 } => {
                let (s, tb, tc, td) = en_ground_params(*ground, *spectrum_type1);
                (*a_gr, s, tb, tc, td)
            }
        }
    }

    /// 🔖️ Registry ids of the four spectrum parameters (S, T_B, T_C, T_D) this model reads.
    pub fn ndp_ids(&self) -> Vec<String> {
        let prefix = match self {
            Self::De { combo, .. } => format!("ndp.en1998.na4.{}", combo.key()),
            Self::En { ground, spectrum_type1, .. } => format!("ndp.en1998.{}.{}", if *spectrum_type1 { "t32" } else { "t33" }, en_ground_class(*ground)),
        };
        ["s", "tb", "tc", "td"].iter().map(|symbol| format!("{prefix}.{symbol}")).collect()
    }

    pub fn elastic_response_spectrum(&self, t: f64) -> f64 {
        let (a_g, s, tb, tc, td) = self.ground_params();
        part_1::elastic_response_spectrum(a_g, s, tb, tc, td, t)
    }
}

fn en_ground_class(ground: char) -> char {
    match ground { 'A' => 'a', 'C' => 'c', 'D' => 'd', 'E' => 'e', _ => 'b' }
}

fn en_ground_params(ground: char, type1: bool) -> (f64, f64, f64, f64) {
    let class = en_ground_class(ground);
    let table = if type1 { "t32" } else { "t33" };
    let n = |symbol: &str| semio_s_plugin_norm_compliance::ndp_number(&format!("ndp.en1998.{table}.{class}.{symbol}"), AnnexChoice::En);
    (n("s"), n("tb"), n("tc"), n("td"))
}

//#region 🔖️Descriptor
/// 🧬️ Descriptor for `s.norm-eurocode-ground.en1998` — handcrafted schema facet leaves.
pub fn en1998_artifact_schema_descriptor() -> semio_framework_schema_registry::ArtifactSchemaDescriptor {
    semio_framework_schema_registry::ArtifactSchemaDescriptor {
        id: "s.norm-eurocode-ground.en1998",
        artifact: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
        snapshot: semio_s_artifact_norm_en1998_model::SNAPSHOT_LEAVES,
        diff: semio_s_artifact_norm_en1998_diff::DIFF_LEAVES,
        mutations: semio_s_artifact_norm_en1998_mutations::MUTATION_LEAVES,
    }
}
//#endregion 🔖️Descriptor

