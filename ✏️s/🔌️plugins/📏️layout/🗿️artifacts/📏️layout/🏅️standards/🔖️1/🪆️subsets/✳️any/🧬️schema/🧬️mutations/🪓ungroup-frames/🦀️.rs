//! 🪓 `ungroup-frames` — dissolves one group; its frames and groups move to the enclosing group. Inverse is `group-frames` of the same frames.

use semio_s_artifact_layout_layout_diff::{layout_groups_diff, LayoutDiff};
use semio_s_artifact_layout_layout_model::groups::GroupChange;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct UngroupFrames {
    pub page_id: String,
    pub id: String,
}

impl UngroupFrames {
    /// ✂️ The change this record authors.
    pub fn change(&self) -> GroupChange<'_> {
        GroupChange::Ungroup { id: &self.id }
    }
}

impl<Op> MutationKind<LayoutSnapshot, Op> for UngroupFrames where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::group_frames::GroupFrames> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "ungroup", entity: "frames", kind: "ungroup-frames", record: "UngroupedFrames" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Ungroup \"{}\"", self.id), &format!("Gruppe \"{}\" auflösen", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for UngroupFrames where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::group_frames::GroupFrames> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_ungroup_frames(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse_ungroup_frames(self, base)
    }
}

pub fn diff_ungroup_frames(payload: &UngroupFrames, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    layout_groups_diff(base, &payload.page_id, &payload.id, payload.change())
}

pub fn inverse_ungroup_frames<Op: From<crate::group_frames::GroupFrames>>(payload: &UngroupFrames, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_ungroup_frames(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    let page = base.pages.iter().find(|page| page.id == payload.page_id).expect("admitted page");
    let held = semio_s_artifact_layout_layout_model::groups::group(&page.groups, &payload.id).expect("admitted group");
    let mut targets: Vec<String> = page.frames.iter().filter(|frame| semio_s_artifact_layout_layout_model::groups::holds_frame(&page.groups, &held.id, frame.id())).map(|frame| frame.id().to_string()).collect();
    targets.sort();
    Ok(vec![Op::from(crate::group_frames::GroupFrames { page_id: payload.page_id.clone(), id: held.id.clone(), name: held.name.clone(), parent_id: held.parent_id.clone(), targets })])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
