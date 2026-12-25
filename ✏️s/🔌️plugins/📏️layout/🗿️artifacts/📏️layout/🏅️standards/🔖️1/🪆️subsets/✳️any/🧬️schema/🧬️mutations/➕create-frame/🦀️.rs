//! ➕️ `create-frame` — inserts a new {@link Frame} into a page's `frames` list (paint-order
//! significant), optionally registering it on one of the page's layers.

use crate::delete_frame;
use semio_s_artifact_layout_layout_diff::{LayoutPagesDelta, PageFramesDelta, PageLayersDelta, PagePatch};
use semio_s_artifact_layout_layout_diff::LayoutPagesModification;
use semio_s_artifact_layout_layout_model::{Frame, Layer, Page};
use semio_s_artifact_layout_layout_diff::LayoutDiff;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region ➕️CreateFrame
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct CreateFrame {
    pub page_id: String,
    pub frame: Frame,
    pub index: Option<usize>,
    pub layer_id: Option<String>,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for CreateFrame where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::delete_frame::DeleteFrame> + From<crate::delete_layer::DeleteLayer> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "frame", kind: "create-frame", record: "CreatedFrame" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Create frame \"{}\"", self.frame.id()), &format!("Rahmen \"{}\" erstellen", self.frame.id()))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.frame.id().to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for CreateFrame where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::delete_frame::DeleteFrame> + From<crate::delete_layer::DeleteLayer> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_create_frame(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse_create_frame(self, base)?
    
    })
}
}
//#endregion ➕️CreateFrame

//#region ➕️CreateFrame
pub fn diff_create_frame(payload: &CreateFrame, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{}\" does not exist.", payload.page_id), [payload.page_id.clone()]);
    };
    if page.frames.iter().any(|frame| frame.id() == payload.frame.id()) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A frame with id \"{}\" already exists on page \"{}\".", payload.frame.id(), payload.page_id), [payload.frame.id().to_string()]);
    }
    let frame = match &payload.layer_id {
        Some(layer_id) => semio_s_artifact_layout_layout_model::frame_in_layer(&payload.frame, layer_id),
        None => payload.frame.clone(),
    };
    let restored = restored_layer(page, payload.layer_id.as_deref());
    let mut target = std::borrow::Cow::Borrowed(page);
    if let Some(layer) = &restored {
        target.to_mut().layers.push(layer.clone());
    }
    if let Err(message) = semio_s_artifact_layout_layout_model::validation::validate_frame_creation(base, &target, &frame) {
        return protocol::MutationOutcome::fatal("mutation.invariant", message, [frame.id().to_string()]);
    }
    let at = payload.index.unwrap_or(page.frames.len()).min(page.frames.len());
    let message = restored.as_ref().map(|layer| format!("Layer \"{}\" was gone and is back for frame \"{}\".", layer.id, frame.id()));
    let layers = restored.map(|layer| PageLayersDelta::insertion(page.layers.len(), layer)).unwrap_or_default();
    let outcome = protocol::MutationOutcome::new(LayoutDiff {
        pages: Some(LayoutPagesDelta { modified: vec![LayoutPagesModification { id: payload.page_id.clone(), patch: PagePatch { frames: PageFramesDelta::insertion(at, frame), layers, ..Default::default() } }], ..Default::default() }),
        ..Default::default()
    });
    match message {
        Some(message) => outcome.info("mutation.cascade", message),
        None => outcome,
    }
}

/// 🩹️ The layer a frame was placed on when its page no longer holds it: someone removed it while the frame was being
/// drawn, so it comes back with the frame and neither edit is lost. A frame that only carries a layer id of its own states
/// no placement and is refused; authoring against the current page always names a held layer.
fn restored_layer(page: &Page, placed: Option<&str>) -> Option<Layer> {
    placed.filter(|id| !id.trim().is_empty() && page.layers.iter().all(|layer| layer.id != *id)).map(|id| Layer { id: id.to_string(), name: "Layer".into(), visible: true, locked: false, object_ids: Vec::new() })
}
//#endregion ➕️CreateFrame

//#region ➕️CreateFrame
pub fn inverse_create_frame<Op: From<crate::delete_frame::DeleteFrame> + From<crate::delete_layer::DeleteLayer>>(payload: &CreateFrame, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_create_frame(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    let restored = base.pages.iter().find(|page| page.id == payload.page_id).and_then(|page| restored_layer(page, payload.layer_id.as_deref()));
    let mut steps = Vec::new();
    if let Some(layer) = restored {
        steps.push(Op::from(crate::delete_layer::DeleteLayer { page_id: payload.page_id.clone(), id: layer.id }));
    }
    steps.push(Op::from(delete_frame::DeleteFrame { page_id: payload.page_id.clone(), frame_id: payload.frame.id().to_string() }));
    Ok(steps)
}
//#endregion ➕️CreateFrame

