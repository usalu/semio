//! ↕️ Replaces the overlay layer order of ONE addressed viewer window.

use super::{GisMapViewerWindowConfig, GisMapViewerWindowConfigDiff, GisMapViewerWindowConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[dsl(keyword = "set-layer-order")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetLayerOrder {
    pub order: Vec<String>,
}

impl protocol::MutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLayerOrder {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "layer-order", kind: "set-layer-order", record: "SetLayerOrder" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set layer order", "Ebenenreihenfolge setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["layerOrder".into()]
    }
}

impl protocol::ColdMutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLayerOrder {
    fn diff(&self, base: &GisMapViewerWindowConfig) -> protocol::MutationOutcome<GisMapViewerWindowConfigDiff> {
        if base.layer_order == self.order {
            return protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff::default()).warning("mutation.no-op", "The map window already holds this value.");
        }
        protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff { layer_order: Some(self.order.clone()), ..Default::default() })
    }
    fn inverse(&self, base: &GisMapViewerWindowConfig) -> Result<Vec<GisMapViewerWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.layer_order != self.order).then(|| GisMapViewerWindowConfigMutation::SetLayerOrder(SetLayerOrder { order: base.layer_order.clone() })).into_iter().collect())
    }
}
