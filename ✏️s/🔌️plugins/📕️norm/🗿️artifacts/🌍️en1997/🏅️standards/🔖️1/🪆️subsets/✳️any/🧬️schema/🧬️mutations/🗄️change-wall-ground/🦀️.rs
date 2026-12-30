//! 🗄️ `change-wall-ground` mutation leaf: replaces `backfill_slope_deg`, `back_batter_deg`, `base_friction_deg`, `backfill_saturated_gamma`, `weight_arm` of one retaining wall; an empty value clears the entry.

use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997RetainingWallsPatch, En1997RetainingWallsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeWallGround {
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub backfill_slope_deg: Option<f64>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub back_batter_deg: Option<f64>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub base_friction_deg: Option<f64>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub backfill_saturated_gamma: Option<f64>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub weight_arm: Option<f64>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeWallGround where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "wall-ground", kind: "change-wall-ground", record: "ChangeWallGround" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change ground and geometry assumptions of the wall", "Baugrund- und Geometrieannahmen der Stützwand ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeWallGround where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        if [self.backfill_slope_deg, self.back_batter_deg, self.base_friction_deg, self.backfill_saturated_gamma, self.weight_arm].into_iter().flatten().any(|value| !value.is_finite()) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
        }
        let Some(row) = base.retaining_walls.iter().find(|row| row.id == self.id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", "Retaining wall missing.", vec![self.id.clone()]);
        };
        if row.backfill_slope_deg == self.backfill_slope_deg && row.back_batter_deg == self.back_batter_deg && row.base_friction_deg == self.base_friction_deg && row.backfill_saturated_gamma == self.backfill_saturated_gamma && row.weight_arm == self.weight_arm {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The retaining wall already has these values.");
        }
        let patch = En1997RetainingWallsPatch {
            backfill_slope_deg: (row.backfill_slope_deg != self.backfill_slope_deg).then_some(self.backfill_slope_deg).flatten(),
            clear_backfill_slope_deg: (row.backfill_slope_deg != self.backfill_slope_deg && self.backfill_slope_deg.is_none()).then_some(true),
            back_batter_deg: (row.back_batter_deg != self.back_batter_deg).then_some(self.back_batter_deg).flatten(),
            clear_back_batter_deg: (row.back_batter_deg != self.back_batter_deg && self.back_batter_deg.is_none()).then_some(true),
            base_friction_deg: (row.base_friction_deg != self.base_friction_deg).then_some(self.base_friction_deg).flatten(),
            clear_base_friction_deg: (row.base_friction_deg != self.base_friction_deg && self.base_friction_deg.is_none()).then_some(true),
            backfill_saturated_gamma: (row.backfill_saturated_gamma != self.backfill_saturated_gamma).then_some(self.backfill_saturated_gamma).flatten(),
            clear_backfill_saturated_gamma: (row.backfill_saturated_gamma != self.backfill_saturated_gamma && self.backfill_saturated_gamma.is_none()).then_some(true),
            weight_arm: (row.weight_arm != self.weight_arm).then_some(self.weight_arm).flatten(),
            clear_weight_arm: (row.weight_arm != self.weight_arm && self.weight_arm.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { retaining_walls: Some(En1997RetainingWallsRows::modification(&self.id, patch)), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.retaining_walls.iter().find(|row| row.id == self.id).map(|row| vec![Op::from(Self { id: self.id.clone(), backfill_slope_deg: row.backfill_slope_deg, back_batter_deg: row.back_batter_deg, base_friction_deg: row.base_friction_deg, backfill_saturated_gamma: row.backfill_saturated_gamma, weight_arm: row.weight_arm })]).unwrap_or_default())
    }
}
