//! 🔒️ Held authenticated parent frontier for a future guest member query.
use super::*;
use semio_hub_ledgers::socket_grants::SocketBindingGuardV1;
use db::CheckpointPublicationSnapshot;

fn valid_snapshot(document: &ProtocolArtifactId, snapshot: &CheckpointPublicationSnapshot) -> bool {
    if snapshot.frontier.document != *document || document.0.is_empty() { return false }
    match (snapshot.frontier.head_seq, snapshot.frontier.commit_seq, &snapshot.head_edit_id) {
        (0, 0, None) => snapshot.frontier.chain_hash == [0; 32],
        (head, commit, Some(edit)) if head > 0 && commit > 0 && commit <= head => !edit.0.is_empty() && edit.0.len() <= 256 && snapshot.frontier.chain_hash != [0; 32],
        _ => false,
    }
}

fn matching_snapshot(document: &ProtocolArtifactId, expected: &CheckpointPublicationSnapshot, actual: &CheckpointPublicationSnapshot) -> bool {
    valid_snapshot(document, expected) && valid_snapshot(document, actual) && actual == expected
}

fn capture_frontier_matches(scope: &DocumentScope, snapshot: &CheckpointPublicationSnapshot, expected: &os_directory::ArtifactFrontier) -> bool {
    valid_snapshot(&db_artifact_id(scope), snapshot)
        && expected.document_id == scope.document_id
        && expected.head_edit_ordinal == snapshot.frontier.head_seq
        && expected.last_commit_seq == snapshot.frontier.commit_seq
        && expected.chain_hash.0 == snapshot.frontier.chain_hash
        && expected.head_edit_id == snapshot.head_edit_id.as_ref().map(|id| id.0.as_str()).unwrap_or("")
}

/// 🔐️ Holds the exact live session bindings and parent write exclusion around one actor snapshot.
/// This is not a roster, guest pair witness, member authorization, or commit capability.
pub(crate) struct MemberQueryFrontierGuard<'a> {
    state: &'a HubState,
    live: &'a SocketLiveLeaseV1,
    handle: &'a db::ArtifactHandle,
    scope: &'a DocumentScope,
    snapshot: CheckpointPublicationSnapshot,
    _bindings: Vec<SocketBindingGuardV1>,
    _write: tokio::sync::OwnedMutexGuard<()>,
}
impl<'a> MemberQueryFrontierGuard<'a> {
    /// 📍️ Captures only the actual matching document actor after live session and policy checks.
    pub(crate) async fn acquire(state: &'a HubState, live: &'a SocketLiveLeaseV1, handle: &'a db::ArtifactHandle, deadline: tokio::time::Instant) -> Option<Self> {
        let SocketAudienceV1::Document(scope) = &live.record.audience else { return None };
        if !matches!(&live.record.subject, SocketSubjectV1::Session { .. }) || !Arc::ptr_eq(&live.ledger, &state.socket_grants) || !live.ledger.is_live(&live.record, &live.id) || handle.document != db_artifact_id(scope) { return None }
        let bindings = tokio::time::timeout_at(deadline, state.socket_binding_gates.share_record(&live.record.subject, &live.record.audience)).await.ok()?;
        let write = tokio::time::timeout_at(deadline, state.socket_binding_gates.document_write(scope).lock_owned()).await.ok()?;
        if !session_is_current(state, live, scope, deadline).await { return None }
        let snapshot = tokio::time::timeout_at(deadline, handle.checkpoint_publication_snapshot()).await.ok()?.ok()?;
        if !valid_snapshot(&db_artifact_id(scope), &snapshot) || !session_is_current(state, live, scope, deadline).await { return None }
        Some(Self { state, live, handle, scope, snapshot, _bindings: bindings, _write: write })
    }
    /// 📥️ Admits capture only against the authenticated socket's exact current frontier.
    pub(crate) async fn acquire_capture(state: &'a HubState, live: &'a SocketLiveLeaseV1, handle: &'a db::ArtifactHandle, expected: &os_directory::ArtifactFrontier, deadline: tokio::time::Instant) -> Option<Self> {
        let guard = Self::acquire(state, live, handle, deadline).await?;
        capture_frontier_matches(guard.scope, &guard.snapshot, expected).then_some(guard)
    }
    /// 🧭️ Borrows the exact actor snapshot while the original session and write gates remain held.
    pub(crate) fn snapshot(&self) -> &CheckpointPublicationSnapshot { &self.snapshot }
    /// 📍️ Borrows the authenticated parent scope protected by this guard.
    pub(crate) fn scope(&self) -> &DocumentScope { self.scope }
    /// 🔄️ Rechecks the same live authority and all actor snapshot fields before a later handoff.
    pub(crate) async fn is_current(&self, deadline: tokio::time::Instant) -> bool {
        if !session_is_current(self.state, self.live, self.scope, deadline).await { return false }
        let Ok(Ok(actual)) = tokio::time::timeout_at(deadline, self.handle.checkpoint_publication_snapshot()).await else { return false };
        matching_snapshot(&db_artifact_id(self.scope), &self.snapshot, &actual) && session_is_current(self.state, self.live, self.scope, deadline).await
    }
}

async fn session_is_current(state: &HubState, live: &SocketLiveLeaseV1, scope: &DocumentScope, deadline: tokio::time::Instant) -> bool {
    if !Arc::ptr_eq(&live.ledger, &state.socket_grants) || !live.ledger.is_live(&live.record, &live.id) { return false }
    let Ok(SocketBindingValidityV1::Active) = tokio::time::timeout_at(deadline, socket_binding_validity(state, &live.record.subject, &live.record.audience)).await else { return false };
    let Ok(SocketBindingValidityV1::Active) = tokio::time::timeout_at(deadline, document_plan_socket_validity(state, &live.record, None)).await else { return false };
    let Ok(Ok(Some(space))) = tokio::time::timeout_at(deadline, state.directory.get_space(&scope.space_id)).await else { return false };
    directory_access_permits(&live.record.subject.access_roles(), DirectoryAccessActionV1::DocumentWrite, Some(space.kind.as_str())) && live.ledger.is_live(&live.record, &live.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn member_query_gate_uses_the_real_scope_writer_exclusion() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let gates = semio_hub_ledgers::socket_grants::SocketBindingGatesV1::default();
        let scope = DocumentScope::new("space-a", "parent-a");
        let other = DocumentScope::new("space-a", "parent-b");
        let gate = gates.document_write(&scope);
        let held = gate.clone().lock_owned().await;
        assert_eq!(gates.document_write(&scope).try_lock().is_err(), fixture["gates"]["sameScopeBlocked"].as_bool().unwrap());
        assert_eq!(gates.document_write(&other).try_lock().is_ok(), fixture["gates"]["otherScopeAvailable"].as_bool().unwrap());
        drop(held);
        assert_eq!(gate.try_lock().is_ok(), fixture["gates"]["releasedAvailable"].as_bool().unwrap());
    }

    #[test]
    fn member_query_rejects_invalid_snapshots_even_when_compared_with_themselves() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let document = ProtocolArtifactId("scope-document".into());
        for case in fixture["selfCases"].as_array().unwrap() {
            let snapshot = CheckpointPublicationSnapshot { authority_generation: 5, frontier: db::engine::Frontier { document: document.clone(), head_seq: case["head"].as_u64().unwrap(), commit_seq: case["commit"].as_u64().unwrap(), chain_hash: [case["hashByte"].as_u64().unwrap().try_into().unwrap(); 32], epoch: 3 }, head_edit_id: case["edit"].as_str().map(|edit| protocol::MutationId(edit.into())) };
            let accepted = case["accepted"].as_bool().unwrap();
            assert_eq!(valid_snapshot(&document, &snapshot), accepted, "{}", case["id"]);
            assert_eq!(matching_snapshot(&document, &snapshot, &snapshot), accepted, "{}", case["id"]);
        }
    }

    #[test]
    fn complete_member_query_frontier_refuses_stale_and_invalid_neutral_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let document = ProtocolArtifactId("scope-document".into());
        for case in fixture["cases"].as_array().unwrap() {
            let edited = case["kind"] == "edited";
            let base = CheckpointPublicationSnapshot { authority_generation: 5, frontier: db::engine::Frontier { document: document.clone(), head_seq: if edited { 1 } else { 0 }, commit_seq: if edited { 1 } else { 0 }, chain_hash: if edited { [7; 32] } else { [0; 32] }, epoch: 3 }, head_edit_id: edited.then(|| protocol::MutationId("edit-a".into())) };
            let mut observed = base.clone();
            match case["change"].as_str().unwrap() {
                "none" => {}, "epoch" => observed.frontier.epoch += 1, "authorityGeneration" => observed.authority_generation += 1,
                "head" => observed.frontier.head_seq += 1, "commit" => observed.frontier.commit_seq += 1, "hash" => observed.frontier.chain_hash[0] ^= 1,
                "edit" => observed.head_edit_id = Some(protocol::MutationId("edit-b".into())), "document" => observed.frontier.document = ProtocolArtifactId("other".into()),
                "invalidGenesis" => observed.frontier.chain_hash[0] = 1, "headAbsent" => observed.head_edit_id = None,
                "genesisHead" => observed.head_edit_id = Some(protocol::MutationId("unexpected".into())), _ => panic!("unknown fixture case"),
            }
            assert_eq!(matching_snapshot(&document, &base, &observed), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
        }
    }
}

#[cfg(test)]
mod capture_tests {
    use super::*;
    #[test]
    fn original_capture_requires_the_exact_socket_frontier() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("📥️capture-frontier.json")).unwrap();
        let scope = DocumentScope::new("space", "doc");
        let document = db_artifact_id(&scope);
        for row in fixture["cases"].as_array().unwrap() {
            let genesis = row["id"] == "genesis";
            let snapshot = CheckpointPublicationSnapshot { authority_generation: 1, frontier: db::engine::Frontier { document: document.clone(), head_seq: if genesis {0} else {3}, commit_seq: if genesis {0} else {2}, chain_hash: if genesis {[0;32]} else {[7;32]}, epoch: 1 }, head_edit_id: (!genesis).then(|| protocol::MutationId("e1".into())) };
            let expected = os_directory::ArtifactFrontier { document_id: row["document"].as_str().unwrap().into(), head_edit_ordinal: row["head"].as_u64().unwrap(), head_edit_id: row["edit"].as_str().unwrap().into(), last_commit_seq: row["commit"].as_u64().unwrap(), chain_hash: os_directory::ArtifactHash([row["hash"].as_u64().unwrap() as u8;32]) };
            assert_eq!(capture_frontier_matches(&scope, &snapshot, &expected), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
        }
    }
}
