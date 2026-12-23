//! 🖥️ Sets the display mode and colour ramp of ONE addressed terrain viewer window.

use super::{GisTerrainViewerWindowConfig, GisTerrainViewerWindowConfigDiff, GisTerrainViewerWindowConfigMutation, TerrainDisplaySettings};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-terrain-display")]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetTerrainDisplay {
    #[dsl(block)]
    pub display: TerrainDisplaySettings,
}

impl protocol::MutationKind<GisTerrainViewerWindowConfig, GisTerrainViewerWindowConfigMutation> for SetTerrainDisplay {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "display", kind: "set-terrain-display", record: "SetTerrainDisplay" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set terrain display", "Geländedarstellung einstellen")
    }

    fn target(&self) -> Vec<String> {
        vec!["display".into()]
    }
}

impl protocol::ColdMutationKind<GisTerrainViewerWindowConfig, GisTerrainViewerWindowConfigMutation> for SetTerrainDisplay {
    fn diff(&self, base: &GisTerrainViewerWindowConfig) -> protocol::MutationOutcome<GisTerrainViewerWindowConfigDiff> {
        if TerrainDisplaySettings::validate(self.display.clone()).is_err() {
            return protocol::MutationOutcome::error("mutation.invalid", "The terrain display mode or colour ramp is unknown.", ["display"]);
        }
        if base.display == self.display {
            return protocol::MutationOutcome::new(GisTerrainViewerWindowConfigDiff::default()).warning("mutation.no-op", "The terrain window already uses this display.");
        }
        protocol::MutationOutcome::new(GisTerrainViewerWindowConfigDiff { camera_json: None, display: Some(self.display.clone()) })
    }

    fn inverse(&self, base: &GisTerrainViewerWindowConfig) -> Result<Vec<GisTerrainViewerWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.display != self.display).then(|| Self { display: base.display.clone() }.into()).into_iter().collect())
    }
}
