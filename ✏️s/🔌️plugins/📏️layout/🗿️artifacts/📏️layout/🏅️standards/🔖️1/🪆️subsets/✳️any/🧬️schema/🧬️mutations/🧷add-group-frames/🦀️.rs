//! 🧷 `add-group-frames` — adds ungrouped frames of the page to one group. Inverse is `set-page-groups`.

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
pub struct AddGroupFrames {
    pub page_id: String,
    pub id: String,
    pub targets: Vec<String>,
}

impl AddGroupFrames {
    /// ✂️ The change this record authors.
    pub fn change(&self) -> GroupChange<'_> {
        GroupChange::Join { id: &self.id, targets: &self.targets }
    }
}

impl<Op> MutationKind<LayoutSnapshot, Op> for AddGroupFrames where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::set_page_groups::SetPageGroups> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "add", entity: "group-frames", kind: "add-group-frames", record: "AddedGroupFrames" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (en, de) = semio_s_artifact_layout_layout_model::layout_label_frames(self.targets.len());
        semio_ui_locale::LocalizedLabel::native(&format!("Add {en} to group \"{}\"", self.id), &format!("{de} in Gruppe \"{}\" aufnehmen", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for AddGroupFrames where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::set_page_groups::SetPageGroups> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_add_group_frames(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse_add_group_frames(self, base)
    }
}

pub fn diff_add_group_frames(payload: &AddGroupFrames, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    layout_groups_diff(base, &payload.page_id, &payload.id, payload.change())
}

pub fn inverse_add_group_frames<Op: From<crate::set_page_groups::SetPageGroups>>(payload: &AddGroupFrames, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_add_group_frames(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    let page = base.pages.iter().find(|page| page.id == payload.page_id).expect("admitted page");
    Ok(vec![Op::from(crate::set_page_groups::SetPageGroups { page_id: payload.page_id.clone(), groups: page.groups.clone() })])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
