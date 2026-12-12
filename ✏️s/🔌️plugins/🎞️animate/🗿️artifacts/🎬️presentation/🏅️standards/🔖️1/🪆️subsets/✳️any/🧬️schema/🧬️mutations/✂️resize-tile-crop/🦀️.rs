//! ✂️ `resize-tile-crop` mutation payload — recrops a figure tile's normalized `x,y,width,height`
//! frame within the shared source (the play app's `patch-tile-crops` gesture).

use crate::diff::PresentationDiff;
use crate::{FigureTileFrame, PresentationSnapshot};
use protocol::{MutationKind, SemanticDescriptor};

//#region 🔹Payload
/// ✂️ Replaces the `tiles` entry addressed by `id`'s `crop` with `new_crop` — the crop rect is
/// always authored as one atomic `x,y,width,height` block, so this is `resize` on the whole extent.
/// Diff/inverse delegate to the sibling `🔺️diff`/`↩️inverse` leaves.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "resize-tile-crop")]
pub struct ResizeTileCrop {
    pub id: String,
    #[dsl(block)]
    pub new_crop: FigureTileFrame,
}

impl<Op> MutationKind<PresentationSnapshot, Op> for ResizeTileCrop
where
    Op: protocol::Mutation<PresentationSnapshot, Diff = PresentationDiff> + From<ResizeTileCrop>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "resize", entity: "tile-crop", kind: "resize-tile-crop", record: "ResizedTileCrop" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Resize tile \"{}\" crop", self.id), &format!("Zuschnitt von Kachel \"{}\" ändern", self.id))
    }

    fn target(&self) -> Vec<String> {
        vec!["tiles".into(), self.id.clone(), "crop".into()]
    }
}

impl<Op> protocol::ColdMutationKind<PresentationSnapshot, Op> for ResizeTileCrop
where
    Op: protocol::ColdMutation<PresentationSnapshot, ReferenceDiff = PresentationDiff> + From<ResizeTileCrop>,
{
    fn diff(&self, base: &PresentationSnapshot) -> protocol::MutationOutcome<PresentationDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &PresentationSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔹Payload
