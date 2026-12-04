//! ↕️ Shooting mutation payload — `ScaleAssets`. The bulk multiplicative-scale gesture. Multiplies every asset in `asset_ids`' current per-axis scale by `(sx, sy, sz)`.

use crate::diff::ShootingDiff;
use crate::ShootingSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ScaleAssets {
    pub asset_ids: Vec<String>,
    pub sx: f64,
    pub sy: f64,
    pub sz: f64,
}

impl<Op> MutationKind<ShootingSnapshot, Op> for ScaleAssets
where
    Op: protocol::Mutation<ShootingSnapshot, Diff = ShootingDiff> + From<ScaleAssets>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "scale", entity: "assets", kind: "scale-assets", record: "ScaledAssets" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.asset_ids.len() {
            1 => semio_ui_locale::LocalizedLabel::native("Scale 1 asset", "1 Asset skalieren"),
            count => semio_ui_locale::LocalizedLabel::native(&format!("Scale {count} assets"), &format!("{count} Assets skalieren")),
        }
    }
    fn target(&self) -> Vec<String> {
        self.asset_ids.clone()
    }
}

impl<Op> protocol::ColdMutationKind<ShootingSnapshot, Op> for ScaleAssets
where
    Op: protocol::ColdMutation<ShootingSnapshot, ReferenceDiff = ShootingDiff> + From<ScaleAssets>,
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
