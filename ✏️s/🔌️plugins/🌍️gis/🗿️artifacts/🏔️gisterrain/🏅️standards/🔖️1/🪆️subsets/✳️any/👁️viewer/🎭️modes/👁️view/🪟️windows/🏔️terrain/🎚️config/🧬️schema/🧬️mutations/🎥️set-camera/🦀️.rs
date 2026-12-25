//! 🎥️ Sets the retained camera of ONE addressed terrain viewer window.

use super::{GisTerrainViewerWindowConfig, GisTerrainViewerWindowConfigDiff, GisTerrainViewerWindowConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-camera")]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetCamera {
    pub camera_json: String,
}

impl protocol::MutationKind<GisTerrainViewerWindowConfig, GisTerrainViewerWindowConfigMutation> for SetCamera {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "camera", kind: "set-camera", record: "SetCamera" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set Camera", "Kamera festlegen")
    }

    fn target(&self) -> Vec<String> {
        vec!["cameraJson".into()]
    }
}

impl protocol::ColdMutationKind<GisTerrainViewerWindowConfig, GisTerrainViewerWindowConfigMutation> for SetCamera {
    fn diff(&self, base: &GisTerrainViewerWindowConfig) -> protocol::MutationOutcome<GisTerrainViewerWindowConfigDiff> {
        if base.camera_json == self.camera_json {
            return protocol::MutationOutcome::new(GisTerrainViewerWindowConfigDiff::default()).warning("mutation.no-op", "The terrain window already holds this camera.");
        }
        protocol::MutationOutcome::new(GisTerrainViewerWindowConfigDiff { camera_json: Some(self.camera_json.clone()), display: None })
    }

    fn inverse(&self, base: &GisTerrainViewerWindowConfig) -> Result<Vec<GisTerrainViewerWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.camera_json != self.camera_json).then(|| Self { camera_json: base.camera_json.clone() }.into()).into_iter().collect())
    }
}
