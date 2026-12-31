//! 🪢️ The retained archive roster and its progress.
use crate::protocol;

pub(crate) fn reconcile_archive_member_progress(completed: u64, total: u64, before: usize, retained: usize, after: usize) -> (u64, u64) {
    (completed.saturating_add((before.saturating_sub(retained) as u64).saturating_mul(3)), total.saturating_add((after.saturating_sub(retained) as u64).saturating_mul(3)))
}

/// 🪢️ Keeps exactly the roster members the head snapshot reaches: a root-owned member survives only when the head projection names its slot, child id and artifact id, and a deeper member only through a surviving parent, so a superseded content-addressed child never stays in the closure. See [`semio_plugin_decl_app::ArtifactApp::genesis_child_pack`].
pub(crate) fn retain_head_reachable_members(members: &mut Vec<protocol::OwnedDocumentMemberPackEntry>, root_id: &str, projected: &[(&str, &str, &str)]) {
    let mut alive = std::collections::BTreeSet::new();
    alive.insert(root_id.to_owned());
    let mut grew = true;
    while grew {
        grew = false;
        for entry in members.iter() {
            if !alive.contains(&entry.owner.parent.artifact_id) {
                continue;
            }
            if entry.owner.parent.artifact_id == root_id && !projected.iter().any(|(slot, child_id, artifact_id)| *slot == entry.owner.slot && *child_id == entry.owner.child_id && *artifact_id == entry.reference.artifact_id) {
                continue;
            }
            if alive.insert(entry.reference.artifact_id.clone()) {
                grew = true;
            }
        }
    }
    members.retain(|entry| alive.contains(&entry.reference.artifact_id));
}

