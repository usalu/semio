//! 🖥️ Reversible mutation for the addressed terrain window's display mode and colour ramp.

use super::super::{GisTerrainWindowConfig, GisTerrainWindowConfigDelta, GisTerrainWindowConfigDiff, GisTerrainWindowConfigMutation, TerrainDisplayChange, TerrainDisplaySettings};
use protocol::{MutationKind, MutationOutcome, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-terrain-display")]
pub struct SetTerrainDisplay {
    #[dsl(block)]
    #[value(default)]
    pub display: Option<TerrainDisplaySettings>,
}

impl MutationKind<GisTerrainWindowConfig, GisTerrainWindowConfigMutation> for SetTerrainDisplay {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "display", kind: "set-terrain-display", record: "SetTerrainDisplay" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set terrain display", "Geländedarstellung einstellen")
    }

    fn target(&self) -> Vec<String> {
        vec!["display".into()]
    }
}

impl protocol::ColdMutationKind<GisTerrainWindowConfig, GisTerrainWindowConfigMutation> for SetTerrainDisplay {
    fn diff(&self, base: &GisTerrainWindowConfig) -> MutationOutcome<GisTerrainWindowConfigDiff> {
        if self.display.clone().map(TerrainDisplaySettings::validate).transpose().is_err() {
            return MutationOutcome::error("mutation.invalid", "The terrain display mode or colour ramp is unknown.", ["display"]);
        }
        if self.display == base.display {
            return MutationOutcome::empty().warning("mutation.no-op", "The terrain display already uses these settings.");
        }
        MutationOutcome::new(GisTerrainWindowConfigDelta {
            display: Some(TerrainDisplayChange { display: self.display.clone() }),
            ..Default::default()
        }.into())
    }

    fn inverse(&self, base: &GisTerrainWindowConfig) -> Result<Vec<GisTerrainWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok(vec![Self { display: base.display.clone() }.into()])
    }
}
