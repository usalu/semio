//! 👪️ `groupSelection`, `ungroupSelection`, `leaveGroup` and `renameGroup` — make, dissolve, leave and name the groups of a page.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::{GROUP_NEEDS_TWO, GROUP_REQUIRED, PAGE_UNKNOWN};
use crate::selection_scope::{entered_group, group_members, selected_by_page, unit_of, whole_units, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_layout_layout_model::groups::outer_group;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::{group_frames::GroupFrames, rename_group::RenameGroup as RenameGroupMutation, ungroup_frames::UngroupFrames};

pub use crate::selection_scope::needs_selection as handle;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "group-selection")]
pub struct GroupSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "ungroup-selection")]
pub struct UngroupSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "leave-group")]
pub struct LeaveGroup {}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rename-page-group")]
pub struct RenamePageGroup {
    pub page_id: String,
    pub group_id: String,
    pub value: String,
}

/// 🎯️ The ids the command names, else the live selection.
pub fn targeted<'a>(ids: &'a [String], selected: &'a [String]) -> &'a [String] {
    if ids.is_empty() { selected } else { ids }
}

/// 👪️ One `group-frames` per page that holds two or more selected units, inside the entered group.
pub fn group(document: &LayoutSnapshot, selected: &[String], mint: impl Fn(&str) -> Result<String, Fault>) -> Result<Arranged, Fault> {
    let mut arranged = Arranged::default();
    for (page, frames) in selected_by_page(document, selected)? {
        let ids: Vec<String> = frames.iter().map(|frame| frame.id().to_string()).collect();
        let container = entered_group(page, &ids);
        let mut targets = whole_units(page, &ids, container);
        let mut units: Vec<Vec<String>> = targets.iter().map(|id| unit_of(page, id, container)).collect();
        units.sort();
        units.dedup();
        if units.len() < 2 {
            continue;
        }
        targets.sort();
        arranged.select.extend(targets.iter().cloned());
        arranged.mutations.push(LayoutMutation::GroupFrames(GroupFrames { page_id: page.id.clone(), id: mint(&page.id)?, name: String::new(), parent_id: container.map(str::to_string), targets }));
    }
    if arranged.mutations.is_empty() {
        return Err(GROUP_NEEDS_TWO.fault());
    }
    Ok(arranged)
}

/// 🪓️ One `ungroup-frames` per selected group; its frames stay selected.
pub fn ungroup(document: &LayoutSnapshot, selected: &[String]) -> Result<Arranged, Fault> {
    let mut arranged = Arranged::default();
    for (page, frames) in selected_by_page(document, selected)? {
        let ids: Vec<String> = frames.iter().map(|frame| frame.id().to_string()).collect();
        let container = entered_group(page, &ids);
        let mut groups: Vec<&str> = ids.iter().filter_map(|id| outer_group(&page.groups, id, container)).collect();
        groups.sort_unstable();
        groups.dedup();
        arranged.select.extend(ids.iter().cloned());
        arranged.mutations.extend(groups.into_iter().map(|id| LayoutMutation::UngroupFrames(UngroupFrames { page_id: page.id.clone(), id: id.to_string() })));
    }
    if arranged.mutations.is_empty() {
        return Err(GROUP_REQUIRED.fault());
    }
    Ok(arranged)
}

/// 🚪️ Selects the entered group as a whole; outside every group it clears the selection.
pub fn leave(document: &LayoutSnapshot, selected: &[String]) -> Emit<LayoutMutation, LayoutConfigMutation> {
    let members = document.pages.iter().find_map(|page| entered_group(page, selected).map(|group_id| group_members(page, group_id)));
    Emit::effect(match members {
        Some(members) => crate::layout_select_effect(&members, "replace"),
        None => crate::layout_clear_selection_effect(),
    })
}

/// 🏷️ Names one group; refused when the page or group does not exist.
pub fn rename(payload: &RenamePageGroup, document: &LayoutSnapshot) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let page = document.pages.iter().find(|page| page.id == payload.page_id).ok_or_else(|| PAGE_UNKNOWN.fault())?;
    let held = page.groups.iter().find(|group| group.id == payload.group_id).ok_or_else(|| GROUP_REQUIRED.fault())?;
    let name = payload.value.trim();
    if name == held.name {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![LayoutMutation::RenameGroup(RenameGroupMutation { page_id: page.id.clone(), id: held.id.clone(), name: name.to_string() })]))
}

/// 🕹️ The dispatch of a rename, which needs no selection.
pub fn handle_rename(payload: &RenamePageGroup, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    rename(payload, doc.snapshot)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
