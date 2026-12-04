//! ↔️ Shooting mutation payload — `DragAssets`. The bulk relative-offset gesture over multiple assets (gumball drag). Relative `(dx, dy, dz)` offset applied to every asset in `asset_ids` — the taxonomy's plural bulk-drag gesture.

use crate::diff::ShootingDiff;
use crate::ShootingSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct DragAssets {
    pub asset_ids: Vec<String>,
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
}

impl<Op> MutationKind<ShootingSnapshot, Op> for DragAssets
where
    Op: protocol::Mutation<ShootingSnapshot, Diff = ShootingDiff> + From<DragAssets>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "drag", entity: "assets", kind: "drag-assets", record: "DraggedAssets" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.asset_ids.len() {
            1 => semio_ui_locale::LocalizedLabel::native("Drag 1 asset", "1 Asset ziehen"),
            count => semio_ui_locale::LocalizedLabel::native(&format!("Drag {count} assets"), &format!("{count} Assets ziehen")),
        }
    }
    fn target(&self) -> Vec<String> {
        self.asset_ids.clone()
    }
}

impl<Op> protocol::ColdMutationKind<ShootingSnapshot, Op> for DragAssets
where
    Op: protocol::ColdMutation<ShootingSnapshot, ReferenceDiff = ShootingDiff> + From<DragAssets>,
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
