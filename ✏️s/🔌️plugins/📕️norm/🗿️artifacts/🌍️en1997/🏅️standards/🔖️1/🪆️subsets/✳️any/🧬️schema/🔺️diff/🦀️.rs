//! 🧬️ En1997 keyed sparse diff — scalar setters, id/index/key keyed row diffs and per-field section patches; no whole-snapshot, whole-list or generic value patch.
//!
//! `apply` is the only snapshot writer and is reachable solely through `protocol::apply_diff`, which mints the `ApplyCapability`.
//! `absorb` coalesces same-key entries (patch∘patch, create∘delete, delete∘create) and `DiffAlgebra::inverse` returns the negative
//! diff, read row by row from the base.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
//#region 🧱️RowGroups
pub use semio_s_artifact_norm_en1997_diff_rows_foundations::{En1997FootingsLoadCasesPatch, En1997FootingsLoadCasesRows, En1997FootingsLoadCasesVariableActionsPatch, En1997FootingsLoadCasesVariableActionsRows, En1997FootingsPatch, En1997FootingsRows, En1997PileGroupsPatch, En1997PileGroupsRows, En1997PilesVariableActionsPatch, En1997PilesVariableActionsRows, En1997PilesPatch, En1997PilesRows, En1997PilesTestProfilesPatch, En1997PilesTestProfilesRows, En1997PlacementsPatch, En1997PlacementsRows, PlacementKey};
pub use semio_s_artifact_norm_en1997_diff_rows_retention::{AnchorKey, En1997AnchorsPatch, En1997AnchorsRows, En1997AnchorsTestsPatch, En1997AnchorsTestsRows, En1997EmbeddedWallsPatch, En1997EmbeddedWallsRows, En1997RetainingWallsPatch, En1997RetainingWallsRows, En1997SlopesPatch, En1997SlopesRows, En1997UpliftCasesPatch, En1997UpliftCasesRows, En1997UpliftCasesVariableActionsPatch, En1997UpliftCasesVariableActionsRows};
pub use semio_s_artifact_norm_en1997_diff_rows_ground::{En1997CharacteristicBasesPatch, En1997CharacteristicBasesRows, En1997InvestigationsPatch, En1997InvestigationsReadingsPatch, En1997InvestigationsReadingsRows, En1997InvestigationsRows, En1997LabTestsPatch, En1997LabTestsPointsPatch, En1997LabTestsPointsRows, En1997LabTestsRows, En1997LayerWatersPatch, En1997LayerWatersRows, En1997LayersPatch, En1997LayersRows};
//#endregion 🧱️RowGroups

/// 🔺️ Keyed sparse diff of the En1997 artifact: scalar setters, keyed row diffs and per-field section patches.
#[derive(Clone, Debug, Default, PartialEq, framework_schema::ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.norm-eurocode-ground.en1997")]
pub struct En1997Diff {
    #[state(artifact)]
    pub structure_id: Option<String>,
    #[state(artifact)]
    pub geotechnical_category: Option<u8>,
    #[state(artifact)]
    pub design_situation: Option<semio_s_artifact_norm_en1997_model::SituationChoice>,
    #[state(artifact)]
    pub design_approach: Option<semio_s_artifact_norm_en1997_model::ApproachChoice>,
    #[state(artifact)]
    pub annex: Option<semio_s_plugin_norm_compliance::AnnexChoice>,
    #[state(artifact)]
    pub groundwater_level: Option<f64>,
    #[state(artifact)]
    pub investigation_depth: Option<f64>,
    #[state(artifact)]
    pub layers: Option<En1997LayersRows>,
    #[state(artifact)]
    pub footings: Option<En1997FootingsRows>,
    #[state(artifact)]
    pub piles: Option<En1997PilesRows>,
    #[state(artifact)]
    pub retaining_walls: Option<En1997RetainingWallsRows>,
    #[state(artifact)]
    pub slopes: Option<En1997SlopesRows>,
    #[state(artifact)]
    pub uplift_cases: Option<En1997UpliftCasesRows>,
    #[state(artifact)]
    pub anchors: Option<En1997AnchorsRows>,
    #[state(artifact)]
    pub embedded_walls: Option<En1997EmbeddedWallsRows>,
    #[state(artifact)]
    pub pile_groups: Option<En1997PileGroupsRows>,
    #[state(artifact)]
    pub lab_tests: Option<En1997LabTestsRows>,
    #[state(artifact)]
    pub layer_waters: Option<En1997LayerWatersRows>,
    #[state(artifact)]
    pub placements: Option<En1997PlacementsRows>,
    #[state(artifact)]
    pub cases: semio_s_plugin_norm_compliance::design_case::CaseRowDelta,
    #[state(artifact)]
    pub investigations: Option<En1997InvestigationsRows>,
    #[state(artifact)]
    pub characteristic_bases: Option<En1997CharacteristicBasesRows>,
}

impl protocol::MutationDiff<En1997Snapshot> for En1997Diff {}

impl protocol::ColdMutationDiff<En1997Snapshot> for En1997Diff {
    fn absorb(&mut self, other: Self) {
        if other.structure_id.is_some() {
            self.structure_id = other.structure_id;
        }
        if other.geotechnical_category.is_some() {
            self.geotechnical_category = other.geotechnical_category;
        }
        if other.design_situation.is_some() {
            self.design_situation = other.design_situation;
        }
        if other.design_approach.is_some() {
            self.design_approach = other.design_approach;
        }
        if other.annex.is_some() {
            self.annex = other.annex;
        }
        if other.groundwater_level.is_some() {
            self.groundwater_level = other.groundwater_level;
        }
        if other.investigation_depth.is_some() {
            self.investigation_depth = other.investigation_depth;
        }
        if let Some(theirs) = other.layers {
            match self.layers.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.layers = Some(theirs),
            }
            self.layers = self.layers.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.footings {
            match self.footings.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.footings = Some(theirs),
            }
            self.footings = self.footings.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.piles {
            match self.piles.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.piles = Some(theirs),
            }
            self.piles = self.piles.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.retaining_walls {
            match self.retaining_walls.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.retaining_walls = Some(theirs),
            }
            self.retaining_walls = self.retaining_walls.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.slopes {
            match self.slopes.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.slopes = Some(theirs),
            }
            self.slopes = self.slopes.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.uplift_cases {
            match self.uplift_cases.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.uplift_cases = Some(theirs),
            }
            self.uplift_cases = self.uplift_cases.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.anchors {
            match self.anchors.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.anchors = Some(theirs),
            }
            self.anchors = self.anchors.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.embedded_walls {
            match self.embedded_walls.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.embedded_walls = Some(theirs),
            }
            self.embedded_walls = self.embedded_walls.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.pile_groups {
            match self.pile_groups.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.pile_groups = Some(theirs),
            }
            self.pile_groups = self.pile_groups.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.lab_tests {
            match self.lab_tests.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.lab_tests = Some(theirs),
            }
            self.lab_tests = self.lab_tests.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.layer_waters {
            match self.layer_waters.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.layer_waters = Some(theirs),
            }
            self.layer_waters = self.layer_waters.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.characteristic_bases {
            match self.characteristic_bases.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.characteristic_bases = Some(theirs),
            }
            self.characteristic_bases = self.characteristic_bases.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.investigations {
            match self.investigations.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.investigations = Some(theirs),
            }
            self.investigations = self.investigations.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.placements {
            match self.placements.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.placements = Some(theirs),
            }
            self.placements = self.placements.take().filter(|rows| !rows.is_empty());
        }
        self.cases.absorb(other.cases);
    }

    fn apply(&self, unpublished: &mut En1997Snapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.structure_id {
            next.structure_id = value.clone();
        }
        if let Some(value) = &self.geotechnical_category {
            next.geotechnical_category = value.clone();
        }
        if let Some(value) = &self.design_situation {
            next.design_situation = value.clone();
        }
        if let Some(value) = &self.design_approach {
            next.design_approach = value.clone();
        }
        if let Some(value) = &self.annex {
            next.annex = value.clone();
        }
        if let Some(value) = &self.groundwater_level {
            next.groundwater_level = value.clone();
        }
        if let Some(value) = &self.investigation_depth {
            next.investigation_depth = value.clone();
        }
        if let Some(rows) = &self.layers {
            next.layers = rows.commit_onto(&base.layers, capability).map_err(|error| error.under(["layers"]))?;
        }
        if let Some(rows) = &self.footings {
            next.footings = rows.commit_onto(&base.footings, capability).map_err(|error| error.under(["footings"]))?;
        }
        if let Some(rows) = &self.piles {
            next.piles = rows.commit_onto(&base.piles, capability).map_err(|error| error.under(["piles"]))?;
        }
        if let Some(rows) = &self.retaining_walls {
            next.retaining_walls = rows.commit_onto(&base.retaining_walls, capability).map_err(|error| error.under(["retaining_walls"]))?;
        }
        if let Some(rows) = &self.slopes {
            next.slopes = rows.commit_onto(&base.slopes, capability).map_err(|error| error.under(["slopes"]))?;
        }
        if let Some(rows) = &self.uplift_cases {
            next.uplift_cases = rows.commit_onto(&base.uplift_cases, capability).map_err(|error| error.under(["uplift_cases"]))?;
        }
        if let Some(rows) = &self.anchors {
            next.anchors = rows.commit_onto(&base.anchors, capability).map_err(|error| error.under(["anchors"]))?;
        }
        if let Some(rows) = &self.embedded_walls {
            next.embedded_walls = rows.commit_onto(&base.embedded_walls, capability).map_err(|error| error.under(["embedded_walls"]))?;
        }
        if let Some(rows) = &self.pile_groups {
            next.pile_groups = rows.commit_onto(&base.pile_groups, capability).map_err(|error| error.under(["pile_groups"]))?;
        }
        if let Some(rows) = &self.lab_tests {
            next.lab_tests = rows.commit_onto(&base.lab_tests, capability).map_err(|error| error.under(["lab_tests"]))?;
        }
        if let Some(rows) = &self.layer_waters {
            next.layer_waters = rows.commit_onto(&base.layer_waters, capability).map_err(|error| error.under(["layer_waters"]))?;
        }
        if let Some(rows) = &self.characteristic_bases {
            next.characteristic_bases = rows.commit_onto(&base.characteristic_bases, capability).map_err(|error| error.under(["characteristic_bases"]))?;
        }
        if let Some(rows) = &self.investigations {
            next.investigations = rows.commit_onto(&base.investigations, capability).map_err(|error| error.under(["investigations"]))?;
        }
        if let Some(rows) = &self.placements {
            next.placements = rows.commit_onto(&base.placements, capability).map_err(|error| error.under(["placements"]))?;
        }
        next.cases = self.cases.commit_onto(&base.cases, capability).map_err(|error| error.under(["cases"]))?;
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<En1997Snapshot> for En1997Diff {
    fn is_empty(&self) -> bool {
        self.structure_id.is_none() && self.geotechnical_category.is_none() && self.design_situation.is_none() && self.design_approach.is_none() && self.annex.is_none() && self.groundwater_level.is_none() && self.investigation_depth.is_none() && self.layers.as_ref().map_or(true, |rows| rows.is_empty()) && self.footings.as_ref().map_or(true, |rows| rows.is_empty()) && self.piles.as_ref().map_or(true, |rows| rows.is_empty()) && self.retaining_walls.as_ref().map_or(true, |rows| rows.is_empty()) && self.slopes.as_ref().map_or(true, |rows| rows.is_empty()) && self.uplift_cases.as_ref().map_or(true, |rows| rows.is_empty()) && self.anchors.as_ref().map_or(true, |rows| rows.is_empty()) && self.embedded_walls.as_ref().map_or(true, |rows| rows.is_empty()) && self.pile_groups.as_ref().map_or(true, |rows| rows.is_empty()) && self.lab_tests.as_ref().map_or(true, |rows| rows.is_empty()) && self.layer_waters.as_ref().map_or(true, |rows| rows.is_empty()) && self.characteristic_bases.as_ref().map_or(true, |rows| rows.is_empty()) && self.investigations.as_ref().map_or(true, |rows| rows.is_empty()) && self.placements.as_ref().map_or(true, |rows| rows.is_empty()) && self.cases.is_empty()
    }
}

impl protocol::ColdDiffAlgebra<En1997Snapshot> for En1997Diff {
    fn inverse(&self, base: &En1997Snapshot) -> Self {
        Self {
            structure_id: self.structure_id.as_ref().map(|_| base.structure_id.clone()),
            geotechnical_category: self.geotechnical_category.as_ref().map(|_| base.geotechnical_category.clone()),
            design_situation: self.design_situation.as_ref().map(|_| base.design_situation.clone()),
            design_approach: self.design_approach.as_ref().map(|_| base.design_approach.clone()),
            annex: self.annex.as_ref().map(|_| base.annex.clone()),
            groundwater_level: self.groundwater_level.as_ref().map(|_| base.groundwater_level.clone()),
            investigation_depth: self.investigation_depth.as_ref().map(|_| base.investigation_depth.clone()),
            layers: self.layers.as_ref().map(|rows| rows.inverse(&base.layers)).filter(|rows| !rows.is_empty()),
            footings: self.footings.as_ref().map(|rows| rows.inverse(&base.footings)).filter(|rows| !rows.is_empty()),
            piles: self.piles.as_ref().map(|rows| rows.inverse(&base.piles)).filter(|rows| !rows.is_empty()),
            retaining_walls: self.retaining_walls.as_ref().map(|rows| rows.inverse(&base.retaining_walls)).filter(|rows| !rows.is_empty()),
            slopes: self.slopes.as_ref().map(|rows| rows.inverse(&base.slopes)).filter(|rows| !rows.is_empty()),
            uplift_cases: self.uplift_cases.as_ref().map(|rows| rows.inverse(&base.uplift_cases)).filter(|rows| !rows.is_empty()),
            anchors: self.anchors.as_ref().map(|rows| rows.inverse(&base.anchors)).filter(|rows| !rows.is_empty()),
            embedded_walls: self.embedded_walls.as_ref().map(|rows| rows.inverse(&base.embedded_walls)).filter(|rows| !rows.is_empty()),
            pile_groups: self.pile_groups.as_ref().map(|rows| rows.inverse(&base.pile_groups)).filter(|rows| !rows.is_empty()),
            lab_tests: self.lab_tests.as_ref().map(|rows| rows.inverse(&base.lab_tests)).filter(|rows| !rows.is_empty()),
            layer_waters: self.layer_waters.as_ref().map(|rows| rows.inverse(&base.layer_waters)).filter(|rows| !rows.is_empty()),
            characteristic_bases: self.characteristic_bases.as_ref().map(|rows| rows.inverse(&base.characteristic_bases)).filter(|rows| !rows.is_empty()),
            investigations: self.investigations.as_ref().map(|rows| rows.inverse(&base.investigations)).filter(|rows| !rows.is_empty()),
            placements: self.placements.as_ref().map(|rows| rows.inverse(&base.placements)).filter(|rows| !rows.is_empty()),
            cases: self.cases.inverse(&base.cases),
        }
    }
}

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `diff` schema facet.
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: semio_s_artifact_norm_en1997_diff_typescript::LEAF, graphql: semio_s_artifact_norm_en1997_diff_graphql::LEAF, json_schema: semio_s_artifact_norm_en1997_diff_json_schema::LEAF, proto: semio_s_artifact_norm_en1997_diff_proto::LEAF };
//#endregion 🍃️FacetLeaves

#[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
pub mod text;

#[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
pub mod binary;
