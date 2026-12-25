//! 🧱 `set-page-groups` — replaces the groups of one page; authored only as the inverse of a change that dissolved a group.

use semio_s_artifact_layout_layout_diff::{layout_groups_diff, LayoutDiff};
use semio_s_artifact_layout_layout_model::groups::GroupChange;
use semio_s_artifact_layout_layout_model::FrameGroup;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetPageGroups {
    pub page_id: String,
    pub groups: Vec<FrameGroup>,
}

impl SetPageGroups {
    /// ✂️ The change this record authors.
    pub fn change(&self) -> GroupChange<'_> {
        GroupChange::Set { groups: &self.groups }
    }
}

impl<Op> MutationKind<LayoutSnapshot, Op> for SetPageGroups where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::set_page_groups::SetPageGroups> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "groups", kind: "set-page-groups", record: "SetGroups" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Restore the groups of page \"{}\"", self.page_id), &format!("Gruppen der Seite \"{}\" wiederherstellen", self.page_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for SetPageGroups where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::set_page_groups::SetPageGroups> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_set_page_groups(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse_set_page_groups(self, base)
    }
}

pub fn diff_set_page_groups(payload: &SetPageGroups, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    layout_groups_diff(base, &payload.page_id, &payload.page_id, payload.change())
}

pub fn inverse_set_page_groups<Op: From<crate::set_page_groups::SetPageGroups>>(payload: &SetPageGroups, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_set_page_groups(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    let page = base.pages.iter().find(|page| page.id == payload.page_id).expect("admitted page");
    Ok(vec![Op::from(SetPageGroups { page_id: payload.page_id.clone(), groups: page.groups.clone() })])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
