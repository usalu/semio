//! 🔲 `resize-source-frame` mutation payload — recrops the shared figure source's normalized
//! `x,y,width,height` frame (the play app's `set-frame` gesture).

use crate::diff::PresentationDiff;
use crate::{FigureTileFrame, PresentationSnapshot};
use protocol::{MutationKind, SemanticDescriptor};

//#region 🔹Payload
/// 🔲 Replaces `source.frame` with `new_frame` — the crop rect is always authored as one atomic
/// `x,y,width,height` block (never a field at a time), so this is `resize` on the whole extent, per
/// the taxonomy's spatial-verb rule. Diff/inverse delegate to the sibling `🔺️diff`/`↩️inverse` leaves.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "resize-source-frame")]
pub struct ResizeSourceFrame {
    #[dsl(block)]
    pub new_frame: FigureTileFrame,
}

impl<Op> MutationKind<PresentationSnapshot, Op> for ResizeSourceFrame
where
    Op: protocol::Mutation<PresentationSnapshot, Diff = PresentationDiff> + From<ResizeSourceFrame>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "resize", entity: "source-frame", kind: "resize-source-frame", record: "ResizedSourceFrame" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Resize source frame to {:.2}x{:.2}", self.new_frame.width, self.new_frame.height), &format!("Größe des Quellrahmens auf {:.2}×{:.2} ändern", self.new_frame.width, self.new_frame.height))
    }

    fn target(&self) -> Vec<String> {
        vec!["source".into(), "frame".into()]
    }
}

impl<Op> protocol::ColdMutationKind<PresentationSnapshot, Op> for ResizeSourceFrame
where
    Op: protocol::ColdMutation<PresentationSnapshot, ReferenceDiff = PresentationDiff> + From<ResizeSourceFrame>,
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
