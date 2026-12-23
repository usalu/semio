//! 🎨️ `edit-paint-layer` — writes a sparse set of RGBA pixel runs into a paint layer's authored
//! pixel-buffer content (one committed brush stroke or fill). Domain-native content edit — taxonomy's
//! `edit` verb ("replace an authored content body"), self-inverse via the overwritten bytes captured
//! from base. NOTE: `📓️taxonomy.md`'s "Domain verbs" section names a bespoke `paint-stroke` verb for
//! this exact gesture, but `paint-stroke` is not present in `command::APPROVED_VERBS` (framework-owned,
//! out of this ticket's writable scope — see this report's `notes`), so `edit` is used instead; a
//! future framework spine change could register `paint-stroke` and this triad would rename to match.

use semio_s_artifact_lowpoly_lowpoly_model::PixelRun;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct EditPaintLayer {
    pub object_id: String,
    pub layer_index: usize,
    pub runs: Vec<PixelRun>,
    /// 🪪️ The id of the layer at the author's `layer_index`, so the edit follows that layer wherever it moves; absent addresses by index.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
}

impl<Op> protocol::MutationKind<LowpolySnapshot, Op> for EditPaintLayer
where
    Op: protocol::Mutation<LowpolySnapshot, Diff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::edit_paint_layer::EditPaintLayer>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "edit", entity: "paint-layer", kind: "edit-paint-layer", record: "EditedPaintLayer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Paint on layer {} of object \"{}\"", self.layer_index, self.object_id), &format!("Auf Ebene {} von Objekt \"{}\" malen", self.layer_index, self.object_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.object_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LowpolySnapshot, Op> for EditPaintLayer
where
    Op: protocol::ColdMutation<LowpolySnapshot, ReferenceDiff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::edit_paint_layer::EditPaintLayer>,
{
    fn diff(&self, base: &LowpolySnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<LowpolySnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Payload
