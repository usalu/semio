//! 🗑️ `delete-layer` removes one empty layer from a page; its inverse restores position and flags through `create-layer` and `update-layer`.

use semio_s_artifact_layout_layout_diff::{LayoutDiff, LayoutPagesDelta, LayoutPagesModification, PageLayersDelta, PagePatch};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct DeleteLayer {
    pub page_id: String,
    pub id: String,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for DeleteLayer where Op: protocol::Mutation<LayoutSnapshot, Diff = LayoutDiff> + From<crate::create_layer::CreateLayer> + From<crate::update_layer::UpdateLayer> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "layer", kind: "delete-layer", record: "DeletedLayer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Delete layer \"{}\"", self.id), &format!("Ebene \"{}\" löschen", self.id)) }
    fn target(&self) -> Vec<String> { vec![self.page_id.clone(), self.id.clone()] }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for DeleteLayer where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = LayoutDiff> + From<crate::create_layer::CreateLayer> + From<crate::update_layer::UpdateLayer> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> { diff_delete_layer(self, base) }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { inverse_delete_layer(self, base) }
}

/// 🔺️ Removes the named layer only while no frame belongs to it.
pub fn diff_delete_layer(payload: &DeleteLayer, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{}\" does not exist.", payload.page_id), [payload.page_id.clone()]);
    };
    let Some(at) = page.layers.iter().position(|layer| layer.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if page.frames.iter().any(|frame| frame.layer_id() == payload.id) || !page.layers[at].object_ids.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A layer can be removed only while it holds no frames.", std::iter::empty::<String>());
    }
    protocol::MutationOutcome::new(LayoutDiff { pages: Some(LayoutPagesDelta { modified: vec![LayoutPagesModification { id: payload.page_id.clone(), patch: PagePatch { layers: PageLayersDelta::removal_by_id(payload.id.clone(), at), ..Default::default() } }], ..Default::default() }), ..Default::default() })
}

/// ↩️ Recreates the layer at its ordinal, then restores non-default flags.
pub fn inverse_delete_layer<Op: From<crate::create_layer::CreateLayer> + From<crate::update_layer::UpdateLayer>>(payload: &DeleteLayer, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_delete_layer(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()) }
    let page = base.pages.iter().find(|page| page.id == payload.page_id).expect("validated page");
    let at = page.layers.iter().position(|layer| layer.id == payload.id).expect("validated layer");
    let layer = &page.layers[at];
    let mut steps = Vec::new();
    if !layer.visible || layer.locked {
        steps.push(Op::from(crate::update_layer::UpdateLayer { page_id: payload.page_id.clone(), layer_id: layer.id.clone(), name: layer.name.clone(), visible: layer.visible, locked: layer.locked }));
    }
    steps.push(Op::from(crate::create_layer::CreateLayer { page_id: payload.page_id.clone(), id: layer.id.clone(), name: layer.name.clone(), index: Some(at) }));
    Ok(steps)
}
