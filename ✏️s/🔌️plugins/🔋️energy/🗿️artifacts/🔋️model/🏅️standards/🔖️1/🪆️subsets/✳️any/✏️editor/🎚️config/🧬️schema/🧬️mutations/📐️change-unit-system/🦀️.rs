//! 📐️ Change the unit system a person reads and types in.

use super::{EnergyModelConfig, EnergyModelConfigDiff, EnergyModelConfigMutation};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

/// 📐️ `change-unit-system`: replaces `unitSystem` (`si` or `ip`) alone; its inverse restores the base's. A local
/// display preference: no model value and no pointer the simulation run reads changes.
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
#[dsl(keyword = "change-unit-system")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeUnitSystem {
    pub system: String,
}

impl ChangeUnitSystem {
    fn of(config: &EnergyModelConfig) -> Self {
        Self { system: config.unit_system.clone() }
    }
}

impl protocol::MutationKind<EnergyModelConfig, EnergyModelConfigMutation> for ChangeUnitSystem {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "unit-system", kind: "change-unit-system", record: "ChangedUnitSystem" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let system = self.system.to_uppercase();
        semio_ui_locale::LocalizedLabel::native(&format!("Show values in {system} units"), &format!("Werte in {system}-Einheiten anzeigen"))
    }
    fn target(&self) -> Vec<String> {
        vec!["unit-system".into()]
    }
}

impl protocol::ColdMutationKind<EnergyModelConfig, EnergyModelConfigMutation> for ChangeUnitSystem {
    fn diff(&self, base: &EnergyModelConfig) -> protocol::MutationOutcome<EnergyModelConfigDiff> {
        protocol::MutationOutcome::new(EnergyModelConfigDiff { unit_system: (base.unit_system != self.system).then(|| self.system.clone()), ..EnergyModelConfigDiff::default() })
    }
    fn inverse(&self, base: &EnergyModelConfig) -> Result<Vec<EnergyModelConfigMutation>, semio_framework_value::ValueError> {
        Ok(vec![EnergyModelConfigMutation::ChangeUnitSystem(Self::of(base))])
    }
}

#[cfg(test)]
#[path = "🧪️tests/⚖️law/🦀️.rs"]
mod law_tests;
