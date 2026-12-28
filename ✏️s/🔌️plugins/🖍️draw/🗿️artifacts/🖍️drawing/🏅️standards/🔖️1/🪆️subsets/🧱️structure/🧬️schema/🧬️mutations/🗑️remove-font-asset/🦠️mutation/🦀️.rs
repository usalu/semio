//! 🗑️ Font asset removal; texts keep the family they name and show it as missing.
use crate::import_font_asset::mutation::{import_font_asset, ImportFontAsset};
use semio_s_artifact_draw_drawing_diff::{DrawingDiff, DrawingFontsDelta};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

/// 🗑️ `remove-font-asset` payload.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "remove-font-asset")]
pub struct RemoveFontAsset {
    pub asset_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
}

/// 🏗️ Wraps the payload in its dispatch variant.
pub fn remove_font_asset<Op: From<RemoveFontAsset>>(asset_id: String) -> Op {
    Op::from(RemoveFontAsset { asset_id: asset_id.into() })
}

impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for RemoveFontAsset where Op: protocol::Mutation<DrawingSnapshot, Diff = DrawingDiff> + From<ImportFontAsset> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "font-asset", kind: "remove-font-asset", record: "RemovedFontAsset" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Remove Font", "Schrift entfernen")
    }
    fn target(&self) -> Vec<String> {
        vec![self.asset_id.to_string_owner()]
    }
}

impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for RemoveFontAsset where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff = DrawingDiff> + From<ImportFontAsset> {
    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
        if base.fonts.get(&self.asset_id).is_none() {
            return protocol::MutationOutcome::fatal("mutation.missing-target", "Font asset no longer exists", [self.asset_id.to_string_owner()]);
        }
        protocol::MutationOutcome::new(DrawingDiff { fonts: Some(DrawingFontsDelta { entries: [(self.asset_id.to_string_owner(), None)].into() }), ..Default::default() })
    }
    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.fonts.get(&self.asset_id).map(|asset| import_font_asset(self.asset_id.to_string_owner(), asset.clone())).into_iter().collect())
    }
}
