//! 👁️ Sets the hidden zones of ONE addressed `energy.model.3d` window.

use super::{EnergyModelWindowConfig, EnergyModelWindowConfigDiff, EnergyModelWindowConfigMutation};

#[derive(
    Clone,
    Debug,
    PartialEq,
    semio_framework_value::ToValue,
    semio_framework_value::FromValue,
    semio_framework_dsl_record_derive::DslRecord,
    dsl::MutationLeaf,
    semio_framework_value::RetireOwned,
    semio_framework_value::CanonicalJsonTree,
    semio_framework_value::RetainedClone,
    semio_framework_value::NativeReceive,
)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[dsl(keyword = "set-hidden-zones")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetHiddenZones {
    pub hidden_zones: Vec<u32>,
}

impl protocol::MutationKind<EnergyModelWindowConfig, EnergyModelWindowConfigMutation> for SetHiddenZones {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "hidden-zones", kind: "set-hidden-zones", record: "SetHiddenZones" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set hidden zones", "Ausgeblendete Zonen setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["hiddenZones".into()]
    }
}

impl protocol::ColdMutationKind<EnergyModelWindowConfig, EnergyModelWindowConfigMutation> for SetHiddenZones {
    fn diff(&self, base: &EnergyModelWindowConfig) -> protocol::MutationOutcome<EnergyModelWindowConfigDiff> {
        if base.hidden_zones == self.hidden_zones {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The 3d window already hides these zones.");
        }
        protocol::MutationOutcome::new(EnergyModelWindowConfigDiff { hidden_zones: Some(self.hidden_zones.clone()), ..Default::default() })
    }
    fn inverse(&self, base: &EnergyModelWindowConfig) -> Result<Vec<EnergyModelWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.hidden_zones != self.hidden_zones).then(|| EnergyModelWindowConfigMutation::SetHiddenZones(Self { hidden_zones: base.hidden_zones.clone() })).into_iter().collect())
    }
}

#[cfg(test)]
#[path = "🧪️tests/⚖️law/🦀️.rs"]
mod law_tests;
