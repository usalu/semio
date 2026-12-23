//! 🪜 `reorder-frame` — moves one page frame one step forward or backward in the paint order.

use semio_s_artifact_layout_layout_diff::{LayoutPagesDelta, PageFramesDelta, PagePatch};
use semio_s_artifact_layout_layout_diff::LayoutPagesModification;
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
pub struct ReorderFrame {
    pub page_id: String,
    pub frame_id: String,
    pub to_index: usize,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for ReorderFrame where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::reorder_frame::ReorderFrame> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "reorder", entity: "frame", kind: "reorder-frame", record: "ReorderFrame" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Restack frame \"{}\"", self.frame_id), &format!("Rahmen \"{}\" umschichten", self.frame_id))
    }
    fn target(&self) -> Vec<String> { vec![self.frame_id.clone()] }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for ReorderFrame where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::reorder_frame::ReorderFrame> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> { diff_reorder_frame(self, base) }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({ inverse_reorder_frame(self, base)? 
    })
}
}

pub fn diff_reorder_frame(payload: &ReorderFrame, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{}\" does not exist.", payload.page_id), [payload.page_id.clone()]);
    };
    let Some(index) = page.frames.iter().position(|frame| frame.id() == payload.frame_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Frame \"{}\" does not exist.", payload.frame_id), [payload.frame_id.clone()]);
    };
    let frame = &page.frames[index];
    if frame.locked() || semio_s_artifact_layout_layout_model::layer_locked(base, page, frame.layer_id()) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "A locked frame stays in its stack position.", [payload.frame_id.clone()]);
    }
    if payload.to_index >= page.frames.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Stack index {} is past the end of {} frames.", payload.to_index, page.frames.len()), [payload.frame_id.clone()]);
    }
    if payload.to_index == index {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The frame already has that stack position.");
    }
    protocol::MutationOutcome::new(LayoutDiff {
        pages: Some(LayoutPagesDelta { modified: vec![LayoutPagesModification { id: payload.page_id.clone(), patch: PagePatch { frames: PageFramesDelta::relocation_by_id(payload.frame_id.clone(), index, payload.to_index), ..Default::default() } }], ..Default::default() }),
        ..Default::default()
    })
}

pub fn inverse_reorder_frame<Op: From<crate::reorder_frame::ReorderFrame>>(payload: &ReorderFrame, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_reorder_frame(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()) }
    let page = base.pages.iter().find(|page| page.id == payload.page_id).expect("validated page");
    let index = page.frames.iter().position(|frame| frame.id() == payload.frame_id).expect("validated frame");
    Ok(vec![Op::from(ReorderFrame { page_id: payload.page_id.clone(), frame_id: payload.frame_id.clone(), to_index: index })])
}
