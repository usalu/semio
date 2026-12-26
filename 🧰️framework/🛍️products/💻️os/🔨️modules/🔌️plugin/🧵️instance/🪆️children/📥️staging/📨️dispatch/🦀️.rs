//! 🧴️ Staged slice of the `dispatch` band of the mounted artifact instance: its `instance-children` members (WP6 step S0 of the instance family).
//!
//! 📨️ Dispatch of the mounted artifact instance: test snapshot helpers, command log, history view, patch and refresh, preview, `dispatch_emit` and transaction groups.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_framework_artifact_reference::ArtifactRef;
use crate::children_components::ChildComposition;
use semio_plugin_decl_views::child_view::{ChildContentView, MemberKeyRef};
use semio_plugin_instance_history::history_components::CommandHistory;
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultFrom};
use std::future::Future;
use std::collections::HashSet;
use semio_plugin_instance_stores::stores_components::InstanceStores;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;

/// 🪜️ The log's steps replayed in order, each the edit ids one gesture made across parent and children: those applied
/// (latest last), those undone and still redoable (next redo last), and those a later step abandoned. An undo moves the
/// latest applied step aside and a redo moves it back, so history rows never count as steps of their own.
struct LoggedSteps<'a> {
    applied: Vec<Vec<&'a str>>,
    undone: Vec<Vec<&'a str>>,
    abandoned: std::collections::HashSet<&'a str>,
}

fn logged_steps<A: ArtifactApp>(history: &CommandHistory<A>) -> LoggedSteps<'_> {
    let mut steps = LoggedSteps { applied: Vec::new(), undone: Vec::new(), abandoned: std::collections::HashSet::new() };
    for entry in history.command_log.iter() {
        match entry.action_id.as_str() {
            "undo" => steps.undone.extend(steps.applied.pop()),
            "redo" => steps.applied.extend(steps.undone.pop()),
            _ => {
                let ids: Vec<&str> = entry.edit_id.iter().map(String::as_str).chain(entry.child_edit_ids.iter().map(String::as_str)).collect();
                if !ids.is_empty() {
                    steps.applied.push(ids);
                    steps.abandoned.extend(steps.undone.drain(..).flatten());
                }
            }
        }
    }
    steps
}

impl<M: ReferenceSpaceMember + MemberFactory + 'static> ChildComposition<M> {
    /// 🧩️ Every live child's TAIL applied edit id, plus whether any child has an edit on
    /// its redo stack — the composed-artifact halves of `can_undo`/`can_redo`/`revertible`. A
    /// `Child`-lane document verb (see `ArtifactToolPublicationLane::Child`) never touches the
    /// parent store at all, so without this the shell disables its own undo control over a
    /// perfectly undoable ledger row. Empty and free for every leaf app: `entries()` yields
    /// nothing when the registry holds no child.
    pub async fn child_history_tails(&self) -> (HashSet<String>, bool) {
        let mut applied_tails = HashSet::new();
        let mut has_redo_tail = false;
        for entry in self.children.entries() {
            if let Some(edit_id) = entry.member.tail_edit_id().await {
                let _ = applied_tails.insert(edit_id);
            }
            if !has_redo_tail {
                has_redo_tail = entry.member.redo_tail().await.is_some();
            }
        }
        (applied_tails, has_redo_tail)
    }

    /// 🧩️↩️ The composite group an `undo`/`redo` moves next, `None` when the next step is the parent's alone. The next step is
    /// the one [`logged_steps`] places on top among what parent and live children can still move: for `undo` the latest
    /// applied step naming an applied tail, for `redo` the latest undone step naming a redo tail. `parent` is
    /// the parent's own tail as `(edit id, group id)` and competes by the same order, grouped or not — a step of members only
    /// made after a grouped or plain parent step is moved before it, and a plain parent step made after it before it. A
    /// child whose tail carries no group id is not a composite gesture and is never a target.
    pub async fn child_group_history_target<A: ArtifactApp>(&self, history: &CommandHistory<A>, action: &str, parent: Option<(String, Option<String>)>) -> Option<String> {
        let mut candidates: Vec<(String, Option<String>)> = Vec::new();
        for entry in self.children.entries() {
            let candidate = if action == "undo" {
                match (entry.member.tail_edit_id().await, entry.member.tail_group_id().await) {
                    (Some(edit_id), Some(group_id)) => Some((edit_id, Some(group_id))),
                    _ => None,
                }
            } else {
                entry.member.redo_tail().await.filter(|(_, group_id)| group_id.is_some())
            };
            candidates.extend(candidate);
        }
        candidates.extend(parent);
        let steps = logged_steps(history);
        if action != "undo" {
            candidates.retain(|(edit_id, _)| !steps.abandoned.contains(edit_id.as_str()));
        }
        let ordered = if action == "undo" { &steps.applied } else { &steps.undone };
        let next = ordered.iter().rev().find_map(|step| candidates.iter().find(|(edit_id, _)| step.contains(&edit_id.as_str())));
        next.or_else(|| candidates.last()).and_then(|(_, group_id)| group_id.clone())
    }


}
