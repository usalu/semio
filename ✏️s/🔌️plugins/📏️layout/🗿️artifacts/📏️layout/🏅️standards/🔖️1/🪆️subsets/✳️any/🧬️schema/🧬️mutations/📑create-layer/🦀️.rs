//! 📑 `create-layer` — appends an empty layer on one page. The inverse is `delete-layer`.

use semio_s_artifact_layout_layout_diff::{LayoutPagesDelta, PageLayersDelta, PagePatch};
use semio_s_artifact_layout_layout_diff::LayoutPagesModification;
use semio_s_artifact_layout_layout_model::Layer;
use semio_s_artifact_layout_layout_diff::LayoutDiff;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct CreateLayer {
    pub page_id: String,
    pub id: String,
    pub name: String,
    pub index: Option<usize>,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for CreateLayer where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::delete_layer::DeleteLayer> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "layer", kind: "create-layer", record: "CreatedLayer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Add layer \"{}\"", self.name), &format!("Ebene \"{}\" hinzufügen", self.name))
    }
    fn target(&self) -> Vec<String> { vec![self.page_id.clone()] }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for CreateLayer where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::delete_layer::DeleteLayer> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> { diff_create_layer(self, base) }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { inverse_create_layer(self, base) }
}

pub fn diff_create_layer(payload: &CreateLayer, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{}\" does not exist.", payload.page_id), [payload.page_id.clone()]);
    };
    if payload.id.trim().is_empty() || payload.name.trim().is_empty() || page.layers.iter().any(|layer| layer.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Each new layer needs a fresh id and a non-empty name.", std::iter::empty::<String>());
    }
    if payload.index.is_some_and(|at| at > page.layers.len()) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Insert index {} is past the end of {} rows.", payload.index.unwrap_or_default(), page.layers.len()), [payload.id.clone()]);
    }
    let layer = Layer { id: payload.id.clone(), name: payload.name.clone(), visible: true, locked: false, object_ids: Vec::new() };
    let at = payload.index.unwrap_or(page.layers.len());
    protocol::MutationOutcome::new(LayoutDiff { pages: Some(LayoutPagesDelta { modified: vec![LayoutPagesModification { id: payload.page_id.clone(), patch: PagePatch { layers: PageLayersDelta::insertion(at, layer), ..Default::default() } }], ..Default::default() }), ..Default::default() })
}

pub fn inverse_create_layer<Op: From<crate::delete_layer::DeleteLayer>>(payload: &CreateLayer, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_create_layer(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()) }
    Ok(vec![Op::from(crate::delete_layer::DeleteLayer { page_id: payload.page_id.clone(), id: payload.id.clone() })])
}
