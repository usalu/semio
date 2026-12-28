//! 📥️ Font asset admission: the event names a stored byte file; the file itself was admitted before the event was made.
use crate::remove_font_asset::mutation::{remove_font_asset, RemoveFontAsset};
use semio_s_artifact_draw_drawing_diff::{DrawingDiff, DrawingFontsDelta};
use semio_s_artifact_draw_drawing_model::fonts::DrawingFontAsset;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

/// 📥️ `import-font-asset` payload.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "import-font-asset")]
pub struct ImportFontAsset {
    pub asset_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    #[dsl(block)]
    pub asset: DrawingFontAsset,
}

/// 🏗️ Wraps the payload in its dispatch variant.
pub fn import_font_asset<Op: From<ImportFontAsset>>(asset_id: String, asset: DrawingFontAsset) -> Op {
    Op::from(ImportFontAsset { asset_id: asset_id.into(), asset })
}

impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for ImportFontAsset where Op: protocol::Mutation<DrawingSnapshot, Diff = DrawingDiff> + From<RemoveFontAsset> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "add", entity: "font-asset", kind: "import-font-asset", record: "AddedFontAsset" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Add Font", "Schrift hinzufügen")
    }
    fn target(&self) -> Vec<String> {
        vec![self.asset_id.to_string_owner()]
    }

    fn references(&self) -> Vec<protocol::BlobReference> {
        self.asset.reference().map(protocol::BlobReference::Bytes).into_iter().collect()
    }
}

impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for ImportFontAsset where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff = DrawingDiff> + From<RemoveFontAsset> {
    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
        let target = [self.asset_id.to_string_owner()];
        if base.fonts.get(&self.asset_id).is_some() {
            return protocol::MutationOutcome::fatal("mutation.duplicate-id", "A font asset with this id exists", target);
        }
        if self.asset_id.is_empty() || self.asset_id.len() > 4096 || self.asset.family.is_empty() || self.asset.family.len() > 512 || !(1..=1000).contains(&self.asset.weight) || self.asset.reference().is_none() || self.asset.byte_size > semio_framework_2d_text_font::identity::MAX_FONT_FILE_BYTES as u64 {
            return protocol::MutationOutcome::fatal("mutation.invariant", "Font asset is out of bounds", target);
        }
        protocol::MutationOutcome::new(DrawingDiff { fonts: Some(DrawingFontsDelta { entries: [(self.asset_id.to_string_owner(), Some(self.asset.clone()))].into() }), ..Default::default() })
    }
    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(if base.fonts.get(&self.asset_id).is_none() { vec![remove_font_asset(self.asset_id.to_string_owner())] } else { Vec::new() })
    }
}
