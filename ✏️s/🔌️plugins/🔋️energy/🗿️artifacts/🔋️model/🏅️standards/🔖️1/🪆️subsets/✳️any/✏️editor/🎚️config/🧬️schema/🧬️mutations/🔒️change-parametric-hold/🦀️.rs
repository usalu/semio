//! 🔒️ Change which results window holds the normal energy simulation back with its parametric runs.

use super::{EnergyModelConfig, EnergyModelConfigDiff, EnergyModelConfigMutation};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

/// 🔒️ `change-parametric-hold`: replaces `parametricHold` (a window id, empty for none) alone; its inverse restores
/// the base's. No model value and no pointer the simulation run reads changes.
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    ToValueDerive,
    FromValueDerive,
    semio_framework_dsl_record_derive::DslRecord,
    semio_framework_dsl_record_derive::DslReceiving,
    semio_framework_value::NativeReceive,
    dsl::MutationLeaf,
    semio_framework_value::RetireOwned,
    semio_framework_value::RetainedClone,
    semio_framework_value::CanonicalJsonTree,
)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
#[dsl(keyword = "change-parametric-hold")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeParametricHold {
    pub window: String,
}

impl protocol::MutationKind<EnergyModelConfig, EnergyModelConfigMutation> for ChangeParametricHold {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "parametric-hold", kind: "change-parametric-hold", record: "ChangedParametricHold" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        if self.window.is_empty() {
            semio_ui_locale::LocalizedLabel::native("Release the normal simulation", "Normale Simulation freigeben")
        } else {
            semio_ui_locale::LocalizedLabel::native("Hold the normal simulation for parametric runs", "Normale Simulation für Parameterläufe zurückhalten")
        }
    }
    fn target(&self) -> Vec<String> {
        vec!["parametric-hold".into()]
    }
}

impl protocol::ColdMutationKind<EnergyModelConfig, EnergyModelConfigMutation> for ChangeParametricHold {
    fn diff(&self, base: &EnergyModelConfig) -> protocol::MutationOutcome<EnergyModelConfigDiff> {
        protocol::MutationOutcome::new(EnergyModelConfigDiff { parametric_hold: (base.parametric_hold != self.window).then(|| self.window.clone()), ..EnergyModelConfigDiff::default() })
    }
    fn inverse(&self, base: &EnergyModelConfig) -> Result<Vec<EnergyModelConfigMutation>, semio_framework_value::ValueError> {
        Ok(vec![EnergyModelConfigMutation::ChangeParametricHold(Self { window: base.parametric_hold.clone() })])
    }
}

#[cfg(test)]
#[path = "🧪️tests/⚖️law/🦀️.rs"]
mod law_tests;
