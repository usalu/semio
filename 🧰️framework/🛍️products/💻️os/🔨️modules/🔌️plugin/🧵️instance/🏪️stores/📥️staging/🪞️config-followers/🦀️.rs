//! 🪞️ Session config that follows its document edit. A verb that declares it
//! ([`ArtifactApp::config_follows_document_edit`]) publishes config rows beside a document edit; the document history
//! moves only the document, so undo, redo and revert are followed here by publishing the rows' inverses or the rows.

use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
use semio_plugin_decl_app::ArtifactApp;
use std::collections::VecDeque;
use std::mem::Discriminant;
use store::os_store::store_schema::ArtifactCommand;
use store::ColdMutation;

use crate::stores_components::InstanceStores;

/// 🧺️ The document edits whose config rows are remembered; the oldest is forgotten first.
pub const CONFIG_FOLLOWERS_MAXIMUM: usize = 64;

/// 🧾️ One document edit and what its operation did to the config: `before` and `after` are the revisions of the settings
/// it wrote, `undone` once history took the edit back, `restored` when the config was given its earlier value then.
struct Follower<M, K> {
    edit: String,
    forward: Vec<M>,
    inverse: Vec<M>,
    before: Vec<(K, u64)>,
    after: Vec<(K, u64)>,
    undone: bool,
    restored: bool,
}

/// 🪞️ The followers of this instance's own document edits, and the edit of the operation publishing now.
///
/// Each setting `K` has a revision that every publication of the person moves on, so a setting changed and changed back
/// still counts as changed.
pub struct ConfigFollowers<M, K = Discriminant<M>> {
    published: Option<(u64, String)>,
    followers: VecDeque<Follower<M, K>>,
    revisions: Vec<(K, u64)>,
    revision: u64,
}

impl<M, K> Default for ConfigFollowers<M, K> {
    fn default() -> Self {
        Self { published: None, followers: VecDeque::new(), revisions: Vec::new(), revision: 0 }
    }
}

fn revision_of<K: PartialEq>(revisions: &[(K, u64)], setting: &K) -> u64 {
    revisions.iter().find(|(known, _)| known == setting).map_or(0, |(_, revision)| *revision)
}

fn unchanged<K: PartialEq>(revisions: &[(K, u64)], expected: &[(K, u64)]) -> bool {
    expected.iter().all(|(setting, revision)| revision_of(revisions, setting) == *revision)
}

fn move_to<K: PartialEq + Clone>(revisions: &mut Vec<(K, u64)>, target: &[(K, u64)]) {
    for (setting, revision) in target {
        match revisions.iter_mut().find(|(known, _)| known == setting) {
            Some(known) => known.1 = *revision,
            None => revisions.push((setting.clone(), *revision)),
        }
    }
}

impl<M: Clone, K: PartialEq + Clone> ConfigFollowers<M, K> {
    pub fn is_empty(&self) -> bool {
        self.followers.is_empty()
    }

    /// 📄️ `operation` published the document edit `edit`; its config rows follow next.
    pub fn document_published(&mut self, operation: u64, edit: String) {
        self.published = Some((operation, edit));
    }

    /// 🎚️ Takes every config publication of the person before it is made: each setting `field` names moves to a new
    /// revision. The `rows` of an operation with a document edit are also remembered, with the `inverse` of each against
    /// the config as it is now. A later publication into the same edit writes the same settings again: its rows replace
    /// the earlier ones, and the first inverse and earlier revisions stay. Only rows that set a value can follow: a row
    /// whose effect its inverse does not name is never restored.
    pub fn record<E>(&mut self, operation: u64, rows: &[M], field: impl Fn(&M) -> K, mut inverse: impl FnMut(&M) -> Result<Vec<M>, E>) -> Result<(), E> {
        let edit = self.published.as_ref().filter(|(published, _)| *published == operation).map(|(_, edit)| edit.clone());
        if rows.is_empty() || (edit.is_none() && self.followers.is_empty()) {
            return Ok(());
        }
        let mut before: Vec<(K, u64)> = Vec::new();
        for row in rows {
            let setting = field(row);
            if !before.iter().any(|(known, _)| *known == setting) {
                let revision = revision_of(&self.revisions, &setting);
                before.push((setting, revision));
            }
        }
        let mut after = before.clone();
        for written in &mut after {
            self.revision += 1;
            written.1 = self.revision;
        }
        let Some(edit) = edit else {
            move_to(&mut self.revisions, &after);
            return Ok(());
        };
        let mut undo = Vec::new();
        for row in rows.iter().rev() {
            undo.extend(inverse(row)?);
        }
        move_to(&mut self.revisions, &after);
        if let Some(earlier) = self.followers.iter().position(|follower| follower.edit == edit).and_then(|at| self.followers.remove(at)) {
            (undo, before) = (earlier.inverse, earlier.before);
        }
        self.followers.push_back(Follower { edit, forward: rows.to_vec(), inverse: undo, before, after, undone: false, restored: false });
        while self.followers.len() > CONFIG_FOLLOWERS_MAXIMUM {
            self.followers.pop_front();
        }
        Ok(())
    }

    /// ⏭️ The rows to publish for the next edit history moved: `applied` answers `Some(true)` for an edit in the
    /// document, `Some(false)` for one that can be redone and `None` for one history does not name. `holds` answers
    /// whether the config still holds what `rows` set. Undone edits are answered newest first, redone ones oldest
    /// first; `None` when the config is where it belongs.
    pub fn next<E>(&mut self, applied: impl Fn(&str) -> Option<bool>, mut holds: impl FnMut(&[M]) -> Result<bool, E>) -> Result<Option<Vec<M>>, E> {
        loop {
            if let Some(follower) = self.followers.iter_mut().rev().find(|follower| !follower.undone && applied(&follower.edit) == Some(false)) {
                follower.restored = unchanged(&self.revisions, &follower.after) && holds(&follower.forward)?;
                follower.undone = true;
                if follower.restored {
                    move_to(&mut self.revisions, &follower.before);
                    return Ok(Some(follower.inverse.clone()));
                }
                continue;
            }
            let Some(follower) = self.followers.iter_mut().find(|follower| follower.undone && applied(&follower.edit) == Some(true)) else { return Ok(None) };
            let again = follower.restored && unchanged(&self.revisions, &follower.before) && holds(&follower.inverse)?;
            follower.undone = false;
            follower.restored = false;
            if again {
                move_to(&mut self.revisions, &follower.after);
                return Ok(Some(follower.forward.clone()));
            }
        }
    }
}

fn config_fault(error: semio_framework_value::ValueError) -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new("history.config-follow"), error.to_string())
}

impl<A: ArtifactApp> InstanceStores<A> {
    /// 📄️ Notes the document edit `operation` of a declaring `verb` just published.
    pub fn note_document_publication(&mut self, operation: u64, verb: &str) {
        if !A::config_follows_document_edit(verb) {
            return;
        }
        if let Some(edit) = self.store.applied_edit_ids().last() {
            let edit = edit.as_str().to_owned();
            self.config_followers.document_published(operation, edit);
        }
    }

    /// 🎚️ Notes the config rows `operation` is about to publish beside its document edit.
    pub fn note_config_publication(&mut self, operation: u64, rows: &[A::ConfigMutation]) -> Result<(), Fault> {
        let config = self.config_store.snapshot_ref();
        self.config_followers.record(operation, rows, std::mem::discriminant, |row| row.inverse(config)).map_err(config_fault)
    }

    /// ⏪️ Publishes what the followed config owes the document history after an undo, redo or revert.
    pub async fn follow_document_edits(&mut self, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        if self.config_followers.is_empty() || self.store.local_step_pending() {
            return Ok(());
        }
        loop {
            let next = {
                let (applied, undone, config) = (self.store.applied_edit_ids(), self.store.redo_edit_ids(), self.config_store.snapshot_ref());
                let status = |edit: &str| {
                    if applied.iter().any(|id| id.as_str() == edit) {
                        Some(true)
                    } else {
                        undone.iter().any(|id| id.as_str() == edit).then_some(false)
                    }
                };
                self.config_followers.next(status, |rows| rows.iter().try_fold(true, |all, row| Ok(all && row.inverse(config)?.contains(row)))).map_err(config_fault)?
            };
            let Some(mutations) = next else { return Ok(()) };
            if mutations.is_empty() {
                continue;
            }
            self.config_store.dispatch(ArtifactCommand::Apply { mutations, transaction: None }, identity).await.map_err(|error| error.into_fault())?;
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
