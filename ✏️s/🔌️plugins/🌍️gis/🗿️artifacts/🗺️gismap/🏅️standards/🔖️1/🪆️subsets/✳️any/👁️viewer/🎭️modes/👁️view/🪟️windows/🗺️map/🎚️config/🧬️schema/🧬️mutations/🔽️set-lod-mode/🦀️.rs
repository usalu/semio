//! 🔽️ Sets the level of detail of ONE addressed viewer window.

use super::{GisMapViewerWindowConfig, GisMapViewerWindowConfigDiff, GisMapViewerWindowConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[dsl(keyword = "set-lod-mode")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetLodMode {
    pub value: String,
}

impl protocol::MutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLodMode {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "lod-mode", kind: "set-lod-mode", record: "SetLodMode" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set level of detail", "Detailstufe setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["lodMode".into()]
    }
}

impl protocol::ColdMutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLodMode {
    fn diff(&self, base: &GisMapViewerWindowConfig) -> protocol::MutationOutcome<GisMapViewerWindowConfigDiff> {
        if base.lod_mode == self.value {
            return protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff::default()).warning("mutation.no-op", "The map window already holds this value.");
        }
        protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff { lod_mode: Some(self.value.clone()), ..Default::default() })
    }
    fn inverse(&self, base: &GisMapViewerWindowConfig) -> Result<Vec<GisMapViewerWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.lod_mode != self.value).then(|| GisMapViewerWindowConfigMutation::SetLodMode(SetLodMode { value: base.lod_mode.clone() })).into_iter().collect())
    }
}
