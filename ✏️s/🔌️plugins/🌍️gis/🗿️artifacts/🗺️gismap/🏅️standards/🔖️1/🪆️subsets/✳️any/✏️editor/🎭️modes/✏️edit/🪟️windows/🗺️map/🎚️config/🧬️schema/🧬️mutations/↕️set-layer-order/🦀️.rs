//! ↕️ Exact replacement of one window's overlay layer order.

use crate::editor::gis2d::modes::edit::windows::map::config::component::{MapWindowConfig, MapWindowConfigDelta, MapWindowConfigDiff};
use protocol::{MutationKind, MutationOutcome, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🧬️Payload
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-layer-order")]
pub struct SetLayerOrder {
    pub order: Vec<String>,
}
//#endregion 🧬️Payload

//#region ⚙️Behavior
impl<Op> MutationKind<MapWindowConfig, Op> for SetLayerOrder
where
    Op: protocol::Mutation<MapWindowConfig, Diff = MapWindowConfigDiff> + From<SetLayerOrder>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "layer-order", kind: "set-layer-order", record: "SetLayerOrder" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set layer order", "Ebenenreihenfolge setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["layerOrder".into()]
    }
}

impl<Op> protocol::ColdMutationKind<MapWindowConfig, Op> for SetLayerOrder
where
    Op: protocol::ColdMutation<MapWindowConfig, ReferenceDiff = MapWindowConfigDiff> + From<SetLayerOrder>,
{
    fn diff(&self, base: &MapWindowConfig) -> MutationOutcome<MapWindowConfigDiff> {
        if base.layer_order == self.order {
            return MutationOutcome::empty().warning("mutation.no-op", "The layer order is already the requested one.");
        }
        MutationOutcome::new(MapWindowConfigDelta { layer_order: Some(self.order.clone()), ..Default::default() }.into())
    }
    fn inverse(&self, base: &MapWindowConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Self { order: base.layer_order.clone() }.into()])
    }
}
//#endregion ⚙️Behavior

//#region 🧪️Contracts
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Contracts
