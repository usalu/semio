//! 📌 Shooting mutation payload — `SetActiveAsset`. A narrow addressed single-field setter on the document root (taxonomy's `set` verb).

use crate::diff::ShootingDiff;
use crate::ShootingSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct SetActiveAsset {
    pub asset_id: Option<String>,
}

impl<Op> MutationKind<ShootingSnapshot, Op> for SetActiveAsset
where
    Op: protocol::Mutation<ShootingSnapshot, Diff = ShootingDiff> + From<SetActiveAsset>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "active-asset", kind: "set-active-asset", record: "SetActiveAsset" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&{
        match &self.asset_id {
            Some(id) => format!("Set active asset to \"{id}\""),
            None => "Clear active asset".into(),
        }
        }, &{
        match &self.asset_id {
            Some(id) => format!("Aktives Asset auf \"{id}\" setzen"),
            None => "Aktives Asset entfernen".into(),
        }
        })
    }
}

impl<Op> protocol::ColdMutationKind<ShootingSnapshot, Op> for SetActiveAsset
where
    Op: protocol::ColdMutation<ShootingSnapshot, ReferenceDiff = ShootingDiff> + From<SetActiveAsset>,
{
    fn diff(&self, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
