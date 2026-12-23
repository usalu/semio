//! 🖼️ Sets the tile render mode of ONE addressed viewer window.

use super::{GisMapViewerWindowConfig, GisMapViewerWindowConfigDiff, GisMapViewerWindowConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[dsl(keyword = "set-render-mode")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetRenderMode {
    pub value: String,
}

impl protocol::MutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetRenderMode {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "render-mode", kind: "set-render-mode", record: "SetRenderMode" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set render mode", "Darstellungsmodus setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["renderMode".into()]
    }
}

impl protocol::ColdMutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetRenderMode {
    fn diff(&self, base: &GisMapViewerWindowConfig) -> protocol::MutationOutcome<GisMapViewerWindowConfigDiff> {
        if base.render_mode == self.value {
            return protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff::default()).warning("mutation.no-op", "The map window already holds this value.");
        }
        protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff { render_mode: Some(self.value.clone()), ..Default::default() })
    }
    fn inverse(&self, base: &GisMapViewerWindowConfig) -> Result<Vec<GisMapViewerWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.render_mode != self.value).then(|| GisMapViewerWindowConfigMutation::SetRenderMode(SetRenderMode { value: base.render_mode.clone() })).into_iter().collect())
    }
}
