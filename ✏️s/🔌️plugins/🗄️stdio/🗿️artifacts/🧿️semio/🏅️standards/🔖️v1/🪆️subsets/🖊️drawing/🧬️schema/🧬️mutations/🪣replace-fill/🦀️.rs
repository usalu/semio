//! 🪣️️ `replace-fill` — whole-value swap of the named style's fill paint: the solid `fill` and the gradient painted
//! over it, so either form replaces the other and the inverse holds the original paint. Addressed by `style_name`,
//! fill lives on the name-keyed `DrawStyle` collection referenced from `DrawNode.style`. A stroke carries no
//! gradient, so `change-stroke-color` states its whole paint.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use crate::schema::snapshot::{DrawGradient, SemioDrawingSnapshot};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceFill {
    pub style_name: String,
    pub new_fill: Option<SemioRgba>,
    pub new_gradient: Option<DrawGradient>,
}

impl<Op> protocol::MutationKind<SemioDrawingSnapshot, Op> for ReplaceFill
where
    Op: protocol::Mutation<SemioDrawingSnapshot, Diff = crate::schema::diff::SemioDrawingDiff> + From<ReplaceFill>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "fill", kind: "replace-fill", record: "ReplacedFill" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Replace fill of style \"{}\"", self.style_name), &format!("Füllung von Stil \"{}\" ersetzen", self.style_name))
    }
    fn target(&self) -> Vec<String> {
        vec![self.style_name.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<SemioDrawingSnapshot, Op> for ReplaceFill
where
    Op: protocol::ColdMutation<SemioDrawingSnapshot, ReferenceDiff = crate::schema::diff::SemioDrawingDiff> + From<ReplaceFill>,
{
    fn diff(&self, base: &SemioDrawingSnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<SemioDrawingSnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &SemioDrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Payload
