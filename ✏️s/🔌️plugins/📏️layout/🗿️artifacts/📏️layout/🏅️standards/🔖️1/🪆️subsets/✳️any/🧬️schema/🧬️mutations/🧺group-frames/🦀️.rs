//! 🧺 `group-frames` — encloses frames of one page in a new group inside `parent_id`; a group among them is taken whole. Inverse is `ungroup-frames`.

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
pub struct GroupFrames {
    pub page_id: String,
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub targets: Vec<String>,
}

impl GroupFrames {
    /// ✂️ The change this record authors.
    pub fn change(&self) -> GroupChange<'_> {
        GroupChange::Group { id: &self.id, name: &self.name, parent_id: self.parent_id.as_deref(), targets: &self.targets }
    }
}

impl<Op> MutationKind<LayoutSnapshot, Op> for GroupFrames where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::ungroup_frames::UngroupFrames> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "group", entity: "frames", kind: "group-frames", record: "GroupedFrames" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&{ let (en, _) = semio_s_artifact_layout_layout_model::layout_label_frames(self.targets.len()); format!("Group {en}") }, &{ let (_, de) = semio_s_artifact_layout_layout_model::layout_label_frames(self.targets.len()); format!("{de} gruppieren") })
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for GroupFrames where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::ungroup_frames::UngroupFrames> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_group_frames(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse_group_frames(self, base)
    }
}

pub fn diff_group_frames(payload: &GroupFrames, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    layout_groups_diff(base, &payload.page_id, &payload.id, payload.change())
}

pub fn inverse_group_frames<Op: From<crate::ungroup_frames::UngroupFrames>>(payload: &GroupFrames, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_group_frames(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    let page = base.pages.iter().find(|page| page.id == payload.page_id).expect("admitted page");
    let _ = page;
    Ok(vec![Op::from(crate::ungroup_frames::UngroupFrames { page_id: payload.page_id.clone(), id: payload.id.clone() })])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
