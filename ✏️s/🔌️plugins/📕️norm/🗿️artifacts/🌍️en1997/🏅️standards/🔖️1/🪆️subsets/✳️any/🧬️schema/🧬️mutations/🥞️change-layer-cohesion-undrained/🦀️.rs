//! 🥞️ `change-layer-cohesion-undrained` mutation leaf: sets `cohesion_undrained` of one soil layer.

use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeLayerCohesionUndrained {
    pub id: String,
    pub new_cohesion_undrained: f64,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeLayerCohesionUndrained where Op: protocol::Mutation<En1997Snapshot, Diff = semio_s_artifact_norm_en1997_diff::En1997Diff> + From<crate::change_layer_cohesion_undrained::ChangeLayerCohesionUndrained> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {
        verb: "change",
        entity: "layer-cohesion-undrained",
        kind: "change-layer-cohesion-undrained",
        record: "ChangedLayerCohesionUndrained",
    };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Undrained shear strength c_u of the soil layer", "Bodenschicht: Undränierte Scherfestigkeit c_u ändern")
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeLayerCohesionUndrained where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = semio_s_artifact_norm_en1997_diff::En1997Diff> + From<crate::change_layer_cohesion_undrained::ChangeLayerCohesionUndrained> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        crate::change_layer_cohesion_undrained::diff::diff(self, base)
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(match crate::change_layer_cohesion_undrained::inverse::inverse(self, base) {
            Some(inverse) => vec![Op::from(inverse)],
            None => Vec::new(),
        })
    }
}

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
