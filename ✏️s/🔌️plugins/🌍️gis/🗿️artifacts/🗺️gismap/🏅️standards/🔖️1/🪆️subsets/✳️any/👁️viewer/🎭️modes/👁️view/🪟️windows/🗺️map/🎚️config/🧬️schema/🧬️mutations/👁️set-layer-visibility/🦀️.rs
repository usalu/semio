//! 👁️ Shows or hides one map layer of ONE addressed viewer window.

use super::{GisMapViewerWindowConfig, GisMapViewerWindowConfigDiff, GisMapViewerWindowConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[dsl(keyword = "set-layer-visibility")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetLayerVisibility {
    pub layer_id: String,
    pub visible: bool,
}

impl SetLayerVisibility {
    /// 🗂️ The sorted hidden-layer set `hidden` becomes under this change.
    pub fn hidden_after(&self, hidden: &[String]) -> Vec<String> {
        let mut next: Vec<String> = hidden.iter().filter(|id| **id != self.layer_id).cloned().collect();
        if !self.visible {
            next.push(self.layer_id.clone());
            next.sort();
        }
        next
    }
}

impl protocol::MutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLayerVisibility {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "layer-visibility", kind: "set-layer-visibility", record: "SetLayerVisibility" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set layer visibility", "Ebenensichtbarkeit setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["hiddenLayers".into()]
    }
}

impl protocol::ColdMutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLayerVisibility {
    fn diff(&self, base: &GisMapViewerWindowConfig) -> protocol::MutationOutcome<GisMapViewerWindowConfigDiff> {
        if base.hidden_layers.contains(&self.layer_id) != self.visible {
            return protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff::default()).warning("mutation.no-op", "The map window already holds this value.");
        }
        protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff { hidden_layers: Some(self.hidden_after(&base.hidden_layers)), ..Default::default() })
    }
    fn inverse(&self, base: &GisMapViewerWindowConfig) -> Result<Vec<GisMapViewerWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.hidden_layers.contains(&self.layer_id) == self.visible).then(|| GisMapViewerWindowConfigMutation::SetLayerVisibility(SetLayerVisibility { layer_id: self.layer_id.clone(), visible: !self.visible })).into_iter().collect())
    }
}
