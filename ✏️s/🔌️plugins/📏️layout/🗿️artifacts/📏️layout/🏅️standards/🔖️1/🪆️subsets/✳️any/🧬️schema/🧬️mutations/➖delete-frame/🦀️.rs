//! ➖️ `delete-frame` — removes a {@link Frame} from a page by id (and every layer's `object_ids`
//! referencing it); inverse recreates it via `create-frame`.

use crate::create_frame;
use semio_s_artifact_layout_layout_diff::{LayoutPagesDelta, PageFramesDelta, PagePatch};
use semio_s_artifact_layout_layout_diff::LayoutPagesModification;
use semio_s_artifact_layout_layout_diff::LayoutDiff;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region ➖️DeleteFrame
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct DeleteFrame {
    pub page_id: String,
    pub frame_id: String,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for DeleteFrame where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::create_frame::CreateFrame> + From<crate::set_page_groups::SetPageGroups> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "frame", kind: "delete-frame", record: "DeletedFrame" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Delete frame \"{}\"", self.frame_id), &format!("Rahmen \"{}\" löschen", self.frame_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.frame_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for DeleteFrame where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::create_frame::CreateFrame> + From<crate::set_page_groups::SetPageGroups> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_delete_frame(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse_delete_frame(self, base)?
    
    })
}
}
//#endregion ➖️DeleteFrame

//#region ➖️DeleteFrame
/// 🧺️ The groups of the page once the frame is gone, when a group lists it.
fn ungrouped_frame(page: &semio_s_artifact_layout_layout_model::Page, frame_id: &str) -> Option<Vec<semio_s_artifact_layout_layout_model::FrameGroup>> {
    let change = semio_s_artifact_layout_layout_model::groups::GroupChange::Without { frame_id };
    (!change.unchanged(&page.groups)).then(|| change.built(&page.groups, &page.frames))
}

pub fn diff_delete_frame(payload: &DeleteFrame, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{}\" does not exist.", payload.page_id), [payload.page_id.clone()]);
    };
    let Some(at) = page.frames.iter().position(|frame| frame.id() == payload.frame_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Frame \"{}\" does not exist on page \"{}\".", payload.frame_id, payload.page_id), [payload.frame_id.clone()]);
    };
    if let Err(message) = semio_s_artifact_layout_layout_model::validation::validate_frame_removal(base, [payload.frame_id.as_str()]) {
        return protocol::MutationOutcome::fatal("mutation.invariant", message, [payload.frame_id.clone()]);
    }
    protocol::MutationOutcome::new(LayoutDiff {
        pages: Some(LayoutPagesDelta { modified: vec![LayoutPagesModification { id: payload.page_id.clone(), patch: PagePatch { frames: PageFramesDelta::removal_by_id(payload.frame_id.clone(), at), groups: ungrouped_frame(page, &payload.frame_id), ..Default::default() } }], ..Default::default() }),
        ..Default::default()
    })
}
//#endregion ➖️DeleteFrame

//#region ➖️DeleteFrame
pub fn inverse_delete_frame<Op: From<crate::create_frame::CreateFrame> + From<crate::set_page_groups::SetPageGroups>>(payload: &DeleteFrame, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_delete_frame(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    Ok((|| {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return Vec::new();
    };
    let Some(index) = page.frames.iter().position(|frame| frame.id() == payload.frame_id) else {
        return Vec::new();
    };
    let frame = page.frames[index].clone();
    let layer_id = page.layers.iter().find(|layer| layer.object_ids.iter().any(|id| id == &payload.frame_id)).map(|layer| layer.id.clone());
    let create = Op::from(create_frame::CreateFrame { page_id: payload.page_id.clone(), frame, index: Some(index), layer_id });
    match ungrouped_frame(page, &payload.frame_id) {
        Some(_) => vec![Op::from(crate::set_page_groups::SetPageGroups { page_id: payload.page_id.clone(), groups: page.groups.clone() }), create],
        None => vec![create],
    }

    })())
}
//#endregion ➖️DeleteFrame

