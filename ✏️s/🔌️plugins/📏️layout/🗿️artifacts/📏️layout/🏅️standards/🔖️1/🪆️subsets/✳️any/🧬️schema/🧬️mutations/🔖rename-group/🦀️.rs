//! 🔖 `rename-group` — names one group; an empty name shows the numbered default of the reader's language.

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
pub struct RenameGroup {
    pub page_id: String,
    pub id: String,
    pub name: String,
}

impl RenameGroup {
    /// ✂️ The change this record authors.
    pub fn change(&self) -> GroupChange<'_> {
        GroupChange::Rename { id: &self.id, name: &self.name }
    }
}

impl<Op> MutationKind<LayoutSnapshot, Op> for RenameGroup where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::rename_group::RenameGroup> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "rename", entity: "group", kind: "rename-group", record: "RenamedGroup" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Rename group \"{}\" to \"{}\"", self.id, self.name), &format!("Gruppe \"{}\" in \"{}\" umbenennen", self.id, self.name))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for RenameGroup where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::rename_group::RenameGroup> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_rename_group(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse_rename_group(self, base)
    }
}

pub fn diff_rename_group(payload: &RenameGroup, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    layout_groups_diff(base, &payload.page_id, &payload.id, payload.change())
}

pub fn inverse_rename_group<Op: From<crate::rename_group::RenameGroup>>(payload: &RenameGroup, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_rename_group(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    let page = base.pages.iter().find(|page| page.id == payload.page_id).expect("admitted page");
    let held = semio_s_artifact_layout_layout_model::groups::group(&page.groups, &payload.id).expect("admitted group");
    Ok(vec![Op::from(RenameGroup { page_id: payload.page_id.clone(), id: payload.id.clone(), name: held.name.clone() })])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
