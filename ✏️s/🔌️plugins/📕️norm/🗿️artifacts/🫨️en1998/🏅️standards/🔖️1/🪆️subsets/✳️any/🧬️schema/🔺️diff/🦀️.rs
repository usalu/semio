//! 🧬️ En1998 diff schema — sparse scalar fields plus keyed row deltas for every list the document owns.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use framework_schema::ArtifactSchema;
use protocol::{ColdDiffAlgebra, DiffAlgebra, MutationDiff};

use semio_s_artifact_norm_en1998_model::En1998Snapshot;
//#region 🧱️RowGroups
pub use semio_s_artifact_norm_en1998_diff_rows_buildings::{En1998BuildingDelta, En1998BuildingPatch, En1998CriticalRegionDelta, En1998CriticalRegionDeltaKey, En1998CriticalRegionPatch, En1998DiaphragmDelta, En1998DiaphragmDeltaKey, En1998DiaphragmPatch, En1998MemberDelta, En1998MemberPatch, En1998StoreyDelta, En1998StoreyPatch, En1998SystemDelta, En1998SystemPatch, En1998TieBeamDelta, En1998TieBeamDeltaKey, En1998TieBeamPatch};
pub use semio_s_artifact_norm_en1998_diff_rows_bridges::{En1998BearingDelta, En1998BearingDeltaKey, En1998BearingPatch, En1998BridgeDelta, En1998BridgePatch, En1998IsolationSystemDelta, En1998IsolationSystemDeltaKey, En1998IsolationSystemPatch, En1998JointDelta, En1998JointDeltaKey, En1998JointPatch, En1998PierBaseDelta, En1998PierBaseDeltaKey, En1998PierBasePatch, En1998PierDelta, En1998PierDeltaKey, En1998PierPatch};
pub use semio_s_artifact_norm_en1998_diff_rows_geotechnical::{En1998AccelerogramDelta, En1998AccelerogramDeltaKey, En1998AccelerogramPatch, En1998FoundationDelta, En1998FoundationPatch, En1998RetainingWallDelta, En1998RetainingWallPatch, En1998SlopeDelta, En1998SlopeDeltaKey, En1998SlopePatch, En1998SoilLayerDelta, En1998SoilLayerPatch};
pub use semio_s_artifact_norm_en1998_diff_rows_assets::{En1998AssessmentDelta, En1998AssessmentPatch, En1998PlacementDelta, En1998PlacementPatch, En1998SiloDelta, En1998SiloPatch, En1998TankDelta, En1998TankPatch, En1998TankShellAssessmentDelta, En1998TankShellAssessmentPatch, En1998TowerDelta, En1998TowerPatch};
pub use semio_s_artifact_norm_en1998_diff_rows_loads::{En1998VariableActionPatch, En1998VariableActionDelta};
//#endregion 🧱️RowGroups

//#region 🔖️Diff
/// 🔺️ Sparse delta for the En1998 artifact: the scalar fields a mutation sets and the keyed row deltas of its lists.
#[derive(Clone, Debug, Default, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.norm-eurocode-ground.en1998")]
pub struct En1998Diff {
    #[state(artifact)]
    pub annex: Option<semio_s_plugin_norm_compliance::AnnexChoice>,
    #[state(artifact)]
    pub site: Option<semio_s_artifact_norm_en1998_model::En1998Site>,
    #[state(artifact)]
    pub buildings: En1998BuildingDelta,
    #[state(artifact)]
    pub bridges: En1998BridgeDelta,
    #[state(artifact)]
    pub assessments: En1998AssessmentDelta,
    #[state(artifact)]
    pub silos: En1998SiloDelta,
    #[state(artifact)]
    pub tanks: En1998TankDelta,
    #[state(artifact)]
    pub foundations: En1998FoundationDelta,
    #[state(artifact)]
    pub retaining_walls: En1998RetainingWallDelta,
    #[state(artifact)]
    pub towers: En1998TowerDelta,
    #[state(artifact)]
    pub soil_layers: En1998SoilLayerDelta,
    #[state(artifact)]
    pub diaphragms: En1998DiaphragmDelta,
    #[state(artifact)]
    pub accelerograms: En1998AccelerogramDelta,
    #[state(artifact)]
    pub piers: En1998PierDelta,
    #[state(artifact)]
    pub bearings: En1998BearingDelta,
    #[state(artifact)]
    pub joints: En1998JointDelta,
    #[state(artifact)]
    pub tie_beams: En1998TieBeamDelta,
    #[state(artifact)]
    pub slopes: En1998SlopeDelta,
    #[state(artifact)]
    pub placements: En1998PlacementDelta,
    #[state(artifact)]
    pub isolation_systems: En1998IsolationSystemDelta,
    #[state(artifact)]
    pub pier_bases: En1998PierBaseDelta,
    #[state(artifact)]
    pub critical_regions: En1998CriticalRegionDelta,
    #[state(artifact)]
    pub cases: semio_s_plugin_norm_compliance::design_case::CaseRowDelta,
    #[state(artifact)]
    pub tank_shell_assessments: En1998TankShellAssessmentDelta,
    #[state(artifact)]
    #[cfg_attr(any(test, feature = "test-support"), serde(skip_serializing_if = "Option::is_none"))]
    #[value(skip_serializing_if = "Option::is_none")]
    pub stated_zeros: Option<semio_s_plugin_norm_compliance::StatedZerosRows>,
}
//#endregion 🔖️Diff

impl En1998Diff {
    /// 🔗️ This edit together with what it does to the stated zeros of `base`: a statement goes when the edit changes or removes its own entry.
    pub fn following(mut self, base: &En1998Snapshot) -> Self {
        if base.stated().is_empty() {
            return self;
        }
        if let Ok(after) = protocol::apply_diff_cold(&self, base) {
            self.stated_zeros = Some(semio_s_plugin_norm_compliance::StatedZerosRows::following(base.stated(), &base.zero_entries(), &after.zero_entries())).filter(|rows| !rows.is_empty());
        }
        self
    }

    /// ↩️ The stated zeros of `base` this edit withdraws; its inverse states them again.
    pub fn withdrawn_zeros(&self, base: &En1998Snapshot) -> Vec<semio_s_plugin_norm_compliance::StatedZero> {
        let withdrawn = |path: &String| self.stated_zeros.as_ref().is_some_and(|rows| rows.withdrawn.contains(path));
        base.stated().iter().filter(|statement| withdrawn(&statement.path)).cloned().collect()
    }
}

impl MutationDiff<En1998Snapshot> for En1998Diff {}

impl protocol::ColdMutationDiff<En1998Snapshot> for En1998Diff {
    fn absorb(&mut self, other: Self) {
        if other.annex.is_some() {
            self.annex = other.annex;
        }
        if other.site.is_some() {
            self.site = other.site;
        }
        self.buildings.absorb(other.buildings);
        self.bridges.absorb(other.bridges);
        self.assessments.absorb(other.assessments);
        self.silos.absorb(other.silos);
        self.tanks.absorb(other.tanks);
        self.tank_shell_assessments.absorb(other.tank_shell_assessments);
        self.foundations.absorb(other.foundations);
        self.retaining_walls.absorb(other.retaining_walls);
        self.towers.absorb(other.towers);
        self.soil_layers.absorb(other.soil_layers);
        self.diaphragms.absorb(other.diaphragms);
        self.accelerograms.absorb(other.accelerograms);
        self.piers.absorb(other.piers);
        self.bearings.absorb(other.bearings);
        self.joints.absorb(other.joints);
        self.tie_beams.absorb(other.tie_beams);
        self.slopes.absorb(other.slopes);
        self.placements.absorb(other.placements);
        self.isolation_systems.absorb(other.isolation_systems);
        self.pier_bases.absorb(other.pier_bases);
        self.critical_regions.absorb(other.critical_regions);
        self.cases.absorb(other.cases);
        if let Some(theirs) = other.stated_zeros {
            match self.stated_zeros.as_mut() {
                Some(ours) => ours.absorb(theirs),
                None => self.stated_zeros = Some(theirs),
            }
        }
    }
    fn apply(&self, unpublished: &mut En1998Snapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.annex {
            next.annex = value.clone();
        }
        if let Some(value) = &self.site {
            next.site = value.clone();
        }
        next.buildings = self.buildings.commit_onto(&base.buildings, capability).map_err(|error| error.under(["buildings"]))?;
        next.bridges = self.bridges.commit_onto(&base.bridges, capability).map_err(|error| error.under(["bridges"]))?;
        next.assessments = self.assessments.commit_onto(&base.assessments, capability).map_err(|error| error.under(["assessments"]))?;
        next.silos = self.silos.commit_onto(&base.silos, capability).map_err(|error| error.under(["silos"]))?;
        next.tanks = self.tanks.commit_onto(&base.tanks, capability).map_err(|error| error.under(["tanks"]))?;
        next.tank_shell_assessments = self.tank_shell_assessments.commit_onto(&base.tank_shell_assessments, capability).map_err(|error| error.under(["tankShellAssessments"]))?;
        next.foundations = self.foundations.commit_onto(&base.foundations, capability).map_err(|error| error.under(["foundations"]))?;
        next.retaining_walls = self.retaining_walls.commit_onto(&base.retaining_walls, capability).map_err(|error| error.under(["retainingWalls"]))?;
        next.towers = self.towers.commit_onto(&base.towers, capability).map_err(|error| error.under(["towers"]))?;
        next.soil_layers = self.soil_layers.commit_onto(&base.soil_layers, capability).map_err(|error| error.under(["soilLayers"]))?;
        next.diaphragms = self.diaphragms.commit_onto(&base.diaphragms, capability).map_err(|error| error.under(["diaphragms"]))?;
        next.accelerograms = self.accelerograms.commit_onto(&base.accelerograms, capability).map_err(|error| error.under(["accelerograms"]))?;
        next.piers = self.piers.commit_onto(&base.piers, capability).map_err(|error| error.under(["piers"]))?;
        next.bearings = self.bearings.commit_onto(&base.bearings, capability).map_err(|error| error.under(["bearings"]))?;
        next.joints = self.joints.commit_onto(&base.joints, capability).map_err(|error| error.under(["joints"]))?;
        next.tie_beams = self.tie_beams.commit_onto(&base.tie_beams, capability).map_err(|error| error.under(["tieBeams"]))?;
        next.slopes = self.slopes.commit_onto(&base.slopes, capability).map_err(|error| error.under(["slopes"]))?;
        next.placements = self.placements.commit_onto(&base.placements, capability).map_err(|error| error.under(["placements"]))?;
        next.isolation_systems = self.isolation_systems.commit_onto(&base.isolation_systems, capability).map_err(|error| error.under(["isolationSystems"]))?;
        next.pier_bases = self.pier_bases.commit_onto(&base.pier_bases, capability).map_err(|error| error.under(["pierBases"]))?;
        next.critical_regions = self.critical_regions.commit_onto(&base.critical_regions, capability).map_err(|error| error.under(["criticalRegions"]))?;
        next.cases = self.cases.commit_onto(&base.cases, capability).map_err(|error| error.under(["cases"]))?;
        if let Some(rows) = &self.stated_zeros {
            next.stated_zeros = Some(rows.applied(base.stated())).filter(|rows| !rows.is_empty());
        }
        *unpublished = next;
        Ok(())
    }
}
impl DiffAlgebra<En1998Snapshot> for En1998Diff {
    fn is_empty(&self) -> bool {
        self.annex.is_none()
            && self.site.is_none()
            && self.buildings.is_empty()
            && self.bridges.is_empty()
            && self.assessments.is_empty()
            && self.silos.is_empty()
            && self.tanks.is_empty()
            && self.tank_shell_assessments.is_empty()
            && self.foundations.is_empty()
            && self.retaining_walls.is_empty()
            && self.towers.is_empty()
            && self.soil_layers.is_empty()
            && self.diaphragms.is_empty()
            && self.accelerograms.is_empty()
            && self.piers.is_empty()
            && self.bearings.is_empty()
            && self.joints.is_empty()
            && self.tie_beams.is_empty()
            && self.slopes.is_empty()
            && self.placements.is_empty()
            && self.isolation_systems.is_empty()
            && self.pier_bases.is_empty()
            && self.critical_regions.is_empty()
            && self.cases.is_empty()
            && self.stated_zeros.as_ref().is_none_or(|rows| rows.is_empty())
    }
}
impl protocol::ColdDiffAlgebra<En1998Snapshot> for En1998Diff {
    fn inverse(&self, base: &En1998Snapshot) -> Self {
        Self {
            annex: self.annex.as_ref().map(|_| base.annex.clone()),
            site: self.site.as_ref().map(|_| base.site.clone()),
            buildings: self.buildings.inverse(&base.buildings),
            bridges: self.bridges.inverse(&base.bridges),
            assessments: self.assessments.inverse(&base.assessments),
            silos: self.silos.inverse(&base.silos),
            tanks: self.tanks.inverse(&base.tanks),
            tank_shell_assessments: self.tank_shell_assessments.inverse(&base.tank_shell_assessments),
            stated_zeros: self.stated_zeros.as_ref().map(|rows| rows.inverse(base.stated())),
            foundations: self.foundations.inverse(&base.foundations),
            retaining_walls: self.retaining_walls.inverse(&base.retaining_walls),
            towers: self.towers.inverse(&base.towers),
            soil_layers: self.soil_layers.inverse(&base.soil_layers),
            diaphragms: self.diaphragms.inverse(&base.diaphragms),
            accelerograms: self.accelerograms.inverse(&base.accelerograms),
            piers: self.piers.inverse(&base.piers),
            bearings: self.bearings.inverse(&base.bearings),
            joints: self.joints.inverse(&base.joints),
            tie_beams: self.tie_beams.inverse(&base.tie_beams),
            slopes: self.slopes.inverse(&base.slopes),
            placements: self.placements.inverse(&base.placements),
            isolation_systems: self.isolation_systems.inverse(&base.isolation_systems),
            pier_bases: self.pier_bases.inverse(&base.pier_bases),
            critical_regions: self.critical_regions.inverse(&base.critical_regions),
            cases: self.cases.inverse(&base.cases),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `diff` schema facet.
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: semio_s_artifact_norm_en1998_diff_typescript::LEAF, graphql: semio_s_artifact_norm_en1998_diff_graphql::LEAF, json_schema: semio_s_artifact_norm_en1998_diff_json_schema::LEAF, proto: semio_s_artifact_norm_en1998_diff_proto::LEAF };
//#endregion 🍃️FacetLeaves

#[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
pub mod text;

#[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
pub mod binary;
