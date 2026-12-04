//! 🔄 Shooting mutation payload — `RotateAssets`. The bulk axis-angle rotation gesture. Composes an `(ax, ay, az, angle)` axis-angle quaternion onto every asset in `asset_ids`.

use crate::diff::ShootingDiff;
use crate::ShootingSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct RotateAssets {
    pub asset_ids: Vec<String>,
    pub ax: f64,
    pub ay: f64,
    pub az: f64,
    pub angle: f64,
}

impl<Op> MutationKind<ShootingSnapshot, Op> for RotateAssets
where
    Op: protocol::Mutation<ShootingSnapshot, Diff = ShootingDiff> + From<RotateAssets>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "rotate", entity: "assets", kind: "rotate-assets", record: "RotatedAssets" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.asset_ids.len() {
            1 => semio_ui_locale::LocalizedLabel::native("Rotate 1 asset", "1 Asset drehen"),
            count => semio_ui_locale::LocalizedLabel::native(&format!("Rotate {count} assets"), &format!("{count} Assets drehen")),
        }
    }
    fn target(&self) -> Vec<String> {
        self.asset_ids.clone()
    }
}

impl<Op> protocol::ColdMutationKind<ShootingSnapshot, Op> for RotateAssets
where
    Op: protocol::ColdMutation<ShootingSnapshot, ReferenceDiff = ShootingDiff> + From<RotateAssets>,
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
